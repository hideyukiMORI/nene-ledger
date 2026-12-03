//! 引数なし起動の選択パネル。入力と描画は同じ配置を使う（ADR 0028）。

use crate::cursor_step::CursorStep;
use crate::intent::Intent;
use crate::root_command::RootCommand;
use crate::startup_choice::StartupChoice;
use crate::window_view::WindowView;
use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::draw_command::DrawCommand;
use nene_ledger_core::frame::Frame;
use nene_ledger_core::palette::Palette;
use nene_ledger_core::pixel_point::PixelPoint;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::pixel_size::PixelSize;
use nene_ledger_core::text_role::TextRole;

/// 入口の選択状態。ファイル選択が無い環境では新規だけを出す。
#[derive(Debug, Clone)]
pub struct StartupPrompt {
    selected: StartupChoice,
    file_chooser: bool,
}

impl StartupPrompt {
    /// 新規作成を選んだ入口。`file_chooser` はOSの選択画面が使えるか。
    #[must_use]
    pub const fn new(file_chooser: bool) -> Self {
        Self {
            selected: StartupChoice::NewTable,
            file_chooser,
        }
    }

    /// 背面へ意図を渡さず、入口の操作だけを受ける。
    pub fn apply(&mut self, intent: Intent, view: WindowView) -> Option<StartupChoice> {
        if intent == Intent::Cancel {
            return Some(StartupChoice::NewTable);
        }
        if intent == Intent::Confirm {
            return Some(self.selected);
        }
        if intent == Intent::Root(RootCommand::OpenFile) && self.file_chooser {
            self.selected = StartupChoice::OpenFile;
            return Some(self.selected);
        }
        if matches!(
            intent,
            Intent::Advance(_)
                | Intent::Move {
                    step: CursorStep::Up | CursorStep::Down | CursorStep::Left | CursorStep::Right,
                    ..
                }
        ) && self.file_chooser
        {
            self.selected = match self.selected {
                StartupChoice::NewTable => StartupChoice::OpenFile,
                StartupChoice::OpenFile => StartupChoice::NewTable,
            };
        }
        if let Intent::Point { at, .. } = intent
            && let Some((choice, _)) = self
                .buttons(view)
                .into_iter()
                .find(|(_, rect)| contains(*rect, at))
        {
            self.selected = choice;
            return Some(choice);
        }
        None
    }

    /// パネルを既存の表のフレームへ重ねる。
    #[must_use]
    pub fn frame(&self, frame: Frame, view: WindowView, palette: Palette) -> Frame {
        let size = frame.size();
        let mut commands = frame.into_commands();
        let panel = self.panel(view);
        commands.push(DrawCommand::Fill {
            rect: panel,
            color: palette.gutter(),
        });
        let rows = if self.file_chooser { 4_u32 } else { 3 };
        let height = panel.size().height() / rows;
        let heading = PixelRect::new(panel.origin(), PixelSize::new(panel.size().width(), height));
        commands.push(text(heading, "どちらで始めますか", view, palette.text()));
        for (choice, rect) in self.buttons(view) {
            commands.push(DrawCommand::Fill {
                rect,
                color: if self.selected == choice {
                    palette.selection()
                } else {
                    palette.background()
                },
            });
            let label = match choice {
                StartupChoice::NewTable => "新しい表を作る",
                StartupChoice::OpenFile => "ファイルを開く…",
            };
            commands.push(text(rect, label, view, palette.text()));
        }
        let bottom = panel.origin().y().saturating_add(panel.size().height());
        let hint = PixelRect::new(
            PixelPoint::new(panel.origin().x(), bottom.saturating_sub(height)),
            PixelSize::new(panel.size().width(), height),
        );
        commands.push(text(
            hint,
            if self.file_chooser {
                "Tab 選択 · Enter 決定 · Esc 新しい表"
            } else {
                "ファイルは引数で指定して開けます"
            },
            view,
            palette.gutter_text(),
        ));
        Frame::new(size, commands)
    }

    fn panel(&self, view: WindowView) -> PixelRect {
        let metrics = view.metrics();
        let width = metrics
            .px(440)
            .min(view.size().width().saturating_sub(metrics.px(16)));
        let rows = if self.file_chooser { 4_u32 } else { 3 };
        let height = metrics
            .line_height()
            .saturating_add(metrics.px(24))
            .saturating_mul(rows);
        let top = view.chrome().title_bar().size().height();
        let available = view.size().height().saturating_sub(top);
        let height = height.min(available);
        PixelRect::new(
            PixelPoint::new(
                view.size().width().saturating_sub(width) / 2,
                top.saturating_add(available.saturating_sub(height) / 2),
            ),
            PixelSize::new(width, height),
        )
    }

    fn buttons(&self, view: WindowView) -> Vec<(StartupChoice, PixelRect)> {
        let panel = self.panel(view);
        let rows = if self.file_chooser { 4_u32 } else { 3 };
        let height = panel.size().height() / rows;
        let padding = view.metrics().px(12).min(panel.size().width() / 4);
        let rect = |index: u32| {
            PixelRect::new(
                PixelPoint::new(
                    panel.origin().x().saturating_add(padding),
                    panel
                        .origin()
                        .y()
                        .saturating_add(height.saturating_mul(index)),
                ),
                PixelSize::new(
                    panel
                        .size()
                        .width()
                        .saturating_sub(padding.saturating_mul(2)),
                    height,
                ),
            )
        };
        let mut buttons = alloc::vec![(StartupChoice::NewTable, rect(1))];
        if self.file_chooser {
            buttons.push((StartupChoice::OpenFile, rect(2)));
        }
        buttons
    }
}

fn contains(rect: PixelRect, point: PixelPoint) -> bool {
    point.x() >= rect.origin().x()
        && point.y() >= rect.origin().y()
        && point.x() < rect.origin().x().saturating_add(rect.size().width())
        && point.y() < rect.origin().y().saturating_add(rect.size().height())
}

fn text(
    rect: PixelRect,
    label: &str,
    view: WindowView,
    color: nene_ledger_core::color::Color,
) -> DrawCommand {
    let metrics = view.metrics();
    DrawCommand::Text {
        baseline: PixelPoint::new(
            rect.origin().x().saturating_add(metrics.px(10)),
            rect.origin()
                .y()
                .saturating_add(rect.size().height().saturating_sub(metrics.line_height()) / 2)
                .saturating_add(metrics.ascent()),
        ),
        text: String::from(label),
        color,
        clip: rect,
        role: TextRole::Chrome,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::selection_mode::SelectionMode;
    use nene_ledger_core::display_scale::DisplayScale;
    use nene_ledger_core::glyph_metrics::GlyphMetrics;
    use nene_ledger_core::window_placement::WindowPlacement;

    fn view(width: u32, height: u32, percent: u32) -> WindowView {
        let scale = DisplayScale::of_percent(percent);
        WindowView::new(
            PixelSize::new(width, height),
            GlyphMetrics::new(scale.px(8), scale.px(18), scale.px(14)).with_scale(scale),
            WindowPlacement::Normal,
            None,
        )
    }

    #[test]
    fn startup_keyboard_keeps_cancel_separate_from_selected_open() {
        let view = view(800, 600, 100);
        let mut prompt = StartupPrompt::new(true);
        assert_eq!(
            prompt.apply(Intent::Confirm, view),
            Some(StartupChoice::NewTable)
        );
        assert_eq!(prompt.apply(Intent::Advance(CursorStep::Right), view), None);
        assert_eq!(
            prompt.apply(Intent::Confirm, view),
            Some(StartupChoice::OpenFile)
        );
        assert_eq!(
            prompt.apply(Intent::Cancel, view),
            Some(StartupChoice::NewTable)
        );
        prompt.apply(Intent::Advance(CursorStep::Left), view);
        assert_eq!(
            prompt.apply(Intent::Confirm, view),
            Some(StartupChoice::NewTable)
        );
        assert_eq!(
            prompt.apply(Intent::Root(RootCommand::OpenFile), view),
            Some(StartupChoice::OpenFile)
        );
    }

    #[test]
    fn startup_without_a_chooser_has_only_the_new_table_choice() {
        let view = view(800, 600, 100);
        let mut prompt = StartupPrompt::new(false);
        assert_eq!(prompt.buttons(view).len(), 1);
        for intent in [
            Intent::Root(RootCommand::OpenFile),
            Intent::Advance(CursorStep::Right),
            Intent::Type('a'),
            Intent::Save,
            Intent::Erase,
        ] {
            assert_eq!(prompt.apply(intent, view), None);
        }
        assert_eq!(
            prompt.apply(Intent::Confirm, view),
            Some(StartupChoice::NewTable)
        );
    }

    #[test]
    fn startup_clicks_use_scaled_visible_buttons_and_ignore_the_background() {
        for (width, height, percent) in [(800, 600, 100), (320, 180, 100), (640, 360, 200)] {
            let view = view(width, height, percent);
            let mut prompt = StartupPrompt::new(true);
            for (choice, rect) in prompt.buttons(view) {
                let at = PixelPoint::new(
                    rect.origin().x() + rect.size().width() / 2,
                    rect.origin().y() + rect.size().height() / 2,
                );
                assert!(at.x() < width && at.y() < height);
                assert_eq!(
                    prompt.apply(
                        Intent::Point {
                            at,
                            mode: SelectionMode::Collapse
                        },
                        view
                    ),
                    Some(choice)
                );
            }
            assert_eq!(
                prompt.apply(
                    Intent::Point {
                        at: PixelPoint::new(0, 0),
                        mode: SelectionMode::Collapse
                    },
                    view
                ),
                None
            );
        }
    }
}
