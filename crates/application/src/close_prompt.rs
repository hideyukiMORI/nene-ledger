//! 未保存のまま閉じるときに尋ねる画面の配置・当たり判定・描画（ADR 0026 の決定 7・ARC-011）。
//!
//! 窓の真ん中に、問いの 1 行と 2〜3 つのボタンを並べた箱を置く。UI は描くだけで、押した位置は意図（`Intent::Point`）で届く。

use alloc::vec::Vec;

use nene_ledger_core::close_word::CloseWord;
use nene_ledger_core::display_width::display_columns;
use nene_ledger_core::draw_command::DrawCommand;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette::Palette;
use nene_ledger_core::pixel_point::PixelPoint;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::pixel_size::PixelSize;
use nene_ledger_core::text_role::TextRole;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::close_choice::CloseChoice;
use crate::detail_key::DetailKey;
use crate::intent::Intent;
use crate::window_view::WindowView;

/// 箱の内側の余白（論理の画素）。
const PADDING: u32 = 16;
/// ボタンの間（論理の画素）。
const GAP: u32 = 12;
/// ボタンの文字の左右の余白（論理の画素）。
const BUTTON_PADDING: u32 = 12;
/// 箱の縁の太さ（論理の画素）。
const EDGE: u32 = 2;

/// 窓 `view` での、尋ねる画面の配置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ClosePrompt {
    view: WindowView,
    outside: Option<bool>,
    language: Language,
}

impl ClosePrompt {
    /// 窓 `view` に置く。
    pub(crate) const fn new(view: WindowView) -> Self {
        Self {
            view,
            outside: None,
            language: Language::Japanese,
        }
    }

    /// 外部変更後の選択。古い原本が読めるときだけ別名保存を出す。
    pub(crate) const fn outside(view: WindowView, rescuable: bool) -> Self {
        Self {
            view,
            outside: Some(rescuable),
            language: Language::Japanese,
        }
    }

    /// 文言を言語 `language` で出す（ボタンの幅と当たり判定も、その文言で決まる）。
    pub(crate) const fn in_language(self, language: Language) -> Self {
        Self { language, ..self }
    }

    fn question(&self) -> &'static str {
        let word = match self.outside {
            None => CloseWord::Unsaved,
            Some(true) => CloseWord::ChangedOutside,
            Some(false) => CloseWord::UnreadableSource,
        };
        wording::text(self.language, Word::Close(word))
    }

    fn choices(&self) -> &[CloseChoice] {
        if self.outside == Some(false) {
            &[CloseChoice::Discard, CloseChoice::Cancel]
        } else {
            &CloseChoice::ALL
        }
    }

    fn label(&self, choice: CloseChoice) -> &'static str {
        let word = match self.outside {
            None => choice.word(),
            Some(_) => choice.outside_word(),
        };
        wording::text(self.language, Word::Close(word))
    }

    /// 文字列 `text` の幅（画素・半角 1 字の幅で数える近似）。
    fn width_of(&self, text: &str) -> u32 {
        display_columns(text).saturating_mul(self.view.metrics().half_width())
    }

    /// ボタンの高さ。
    fn button_height(&self) -> u32 {
        let metrics = self.view.metrics();
        metrics.line_height().saturating_add(metrics.px(PADDING))
    }

    /// ボタンの幅。
    fn button_width(&self, choice: CloseChoice) -> u32 {
        self.width_of(self.label(choice))
            .saturating_add(self.view.metrics().px(BUTTON_PADDING).saturating_mul(2))
    }

    /// ボタンの幅の合計（間を含む）。
    fn buttons_width(&self) -> u32 {
        let count = u32::try_from(self.choices().len()).unwrap_or(3);
        let gaps = self
            .view
            .metrics()
            .px(GAP)
            .saturating_mul(count.saturating_sub(1));
        self.choices()
            .iter()
            .map(|&choice| self.button_width(choice))
            .fold(gaps, u32::saturating_add)
    }

    /// 箱の矩形（窓の真ん中・窓に収める）。
    pub(crate) fn frame(&self) -> PixelRect {
        let metrics = self.view.metrics();
        let padding = metrics.px(PADDING);
        let inner = self.width_of(self.question()).max(self.buttons_width());
        let width = inner
            .saturating_add(padding.saturating_mul(2))
            .min(self.view.size().width());
        let height = metrics
            .line_height()
            .saturating_add(self.button_height())
            .saturating_add(padding.saturating_mul(3))
            .min(self.view.size().height());
        let left = self.view.size().width().saturating_sub(width) / 2;
        let top = self.view.size().height().saturating_sub(height) / 2;
        PixelRect::new(PixelPoint::new(left, top), PixelSize::new(width, height))
    }

    /// ボタンの矩形（左から `CloseChoice::ALL` の順）。
    pub(crate) fn buttons(&self) -> Vec<(CloseChoice, PixelRect)> {
        let metrics = self.view.metrics();
        let frame = self.frame();
        let padding = metrics.px(PADDING);
        let top = frame
            .origin()
            .y()
            .saturating_add(padding.saturating_mul(2))
            .saturating_add(metrics.line_height());
        let mut left = frame.origin().x().saturating_add(padding);
        self.choices()
            .iter()
            .copied()
            .map(|choice| {
                let width = self.button_width(choice);
                let rect = PixelRect::new(
                    PixelPoint::new(left, top),
                    PixelSize::new(width, self.button_height()),
                );
                left = left.saturating_add(width).saturating_add(metrics.px(GAP));
                (choice, rect)
            })
            .collect()
    }

    /// 窓の中の位置 `at` のボタン。ボタンの外なら `None`。
    pub(crate) fn choice_at(&self, at: PixelPoint) -> Option<CloseChoice> {
        self.buttons()
            .into_iter()
            .find(|&(_, rect)| contains(rect, at))
            .map(|(choice, _)| choice)
    }

    /// 確認画面の共通のキーとクリック。救出できない時のEnterは取消を既定にする。
    pub(crate) fn choice_for(&self, intent: Intent) -> Option<CloseChoice> {
        let choice = match intent {
            Intent::Type('s' | 'S') | Intent::Confirm => Some(CloseChoice::Save),
            Intent::Type('d' | 'D') => Some(CloseChoice::Discard),
            Intent::Cancel => Some(CloseChoice::Cancel),
            Intent::Point { at, .. } | Intent::DoubleClick { at, .. } => self.choice_at(at),
            Intent::Scroll(_)
            | Intent::Move { .. }
            | Intent::Drag { .. }
            | Intent::Release
            | Intent::GoTo(_)
            | Intent::OpenGoTo
            | Intent::SelectAll
            | Intent::SelectRows
            | Intent::SelectColumns
            | Intent::MoveColumns(_)
            | Intent::ResetColumns
            | Intent::ResetWidths
            | Intent::FreezeColumns
            | Intent::UnfreezeColumns
            | Intent::Copy
            | Intent::Cut
            | Intent::OpenFind { .. }
            | Intent::FindAgain { .. }
            | Intent::FindToggle(_)
            | Intent::ReplaceAll
            | Intent::Detail(DetailKey::Toggle | DetailKey::SwitchTyping)
            | Intent::Vim(_)
            | Intent::ToggleReadOnly
            | Intent::Theme(_)
            | Intent::Zoom(_)
            | Intent::OpenPalette
            | Intent::Type(_)
            | Intent::Erase
            | Intent::Edit(_)
            | Intent::Delete
            | Intent::BreakLine
            | Intent::FillSelection
            | Intent::Advance(_)
            | Intent::Save
            | Intent::SaveAs
            | Intent::Root(_)
            | Intent::Paste
            | Intent::Undo
            | Intent::Redo
            | Intent::InsertRows(_)
            | Intent::RemoveRows
            | Intent::InsertColumns(_)
            | Intent::RemoveColumns
            | Intent::InsertHere
            | Intent::InsertAfterHere
            | Intent::RemoveHere
            | Intent::TrimExtraCells => None,
        };
        match choice {
            Some(CloseChoice::Save) if self.outside == Some(false) => {
                (intent == Intent::Confirm).then_some(CloseChoice::Cancel)
            }
            other => other,
        }
    }

    /// 描画命令（色は `colors`）。
    pub(crate) fn paint(&self, colors: Palette) -> Vec<DrawCommand> {
        let metrics = self.view.metrics();
        let frame = self.frame();
        let edge = metrics.px(EDGE);
        let mut commands = Vec::new();
        commands.push(DrawCommand::Fill {
            rect: frame,
            color: colors.cursor(),
        });
        commands.push(DrawCommand::Fill {
            rect: inset(frame, edge),
            color: colors.background(),
        });
        let padding = metrics.px(PADDING);
        let question = PixelPoint::new(
            frame.origin().x().saturating_add(padding),
            frame
                .origin()
                .y()
                .saturating_add(padding)
                .saturating_add(metrics.ascent()),
        );
        commands.push(DrawCommand::Text {
            baseline: question,
            text: alloc::string::String::from(self.question()),
            color: colors.text(),
            clip: frame,
            role: TextRole::Chrome,
        });
        for (choice, rect) in self.buttons() {
            let fill = match choice {
                CloseChoice::Save => colors.selection(),
                CloseChoice::Discard | CloseChoice::Cancel => colors.gutter(),
            };
            commands.push(DrawCommand::Fill { rect, color: fill });
            let spare = rect.size().height().saturating_sub(metrics.line_height());
            let baseline = PixelPoint::new(
                rect.origin().x().saturating_add(metrics.px(BUTTON_PADDING)),
                rect.origin()
                    .y()
                    .saturating_add(spare / 2)
                    .saturating_add(metrics.ascent()),
            );
            commands.push(DrawCommand::Text {
                baseline,
                text: alloc::string::String::from(self.label(choice)),
                color: colors.text(),
                clip: rect,
                role: TextRole::Chrome,
            });
        }
        commands
    }
}

/// `rect` が `at` を含むか。
fn contains(rect: PixelRect, at: PixelPoint) -> bool {
    let (left, top) = (rect.origin().x(), rect.origin().y());
    at.x() >= left
        && at.y() >= top
        && at.x() < left.saturating_add(rect.size().width())
        && at.y() < top.saturating_add(rect.size().height())
}

/// `rect` を四方から `by` だけ縮めた矩形。
fn inset(rect: PixelRect, by: u32) -> PixelRect {
    PixelRect::new(
        PixelPoint::new(
            rect.origin().x().saturating_add(by),
            rect.origin().y().saturating_add(by),
        ),
        PixelSize::new(
            rect.size().width().saturating_sub(by.saturating_mul(2)),
            rect.size().height().saturating_sub(by.saturating_mul(2)),
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use nene_ledger_core::glyph_metrics::GlyphMetrics;
    use nene_ledger_core::window_placement::WindowPlacement;

    fn view() -> WindowView {
        WindowView::new(
            PixelSize::new(1000, 600),
            GlyphMetrics::new(8, 16, 12),
            WindowPlacement::Normal,
            None,
        )
    }

    #[test]
    fn outside_rescue_choices_match_the_available_source_and_enter_is_safe() {
        let available = ClosePrompt::outside(view(), true);
        assert_eq!(available.buttons().len(), 3);
        assert_eq!(
            available.choice_for(Intent::Confirm),
            Some(CloseChoice::Save)
        );
        let lost = ClosePrompt::outside(view(), false);
        assert_eq!(lost.buttons().len(), 2);
        assert_eq!(lost.choice_for(Intent::Confirm), Some(CloseChoice::Cancel));
        assert_eq!(lost.choice_for(Intent::Type('s')), None);
        for (choice, rect) in lost.buttons() {
            assert_ne!(choice, CloseChoice::Save);
            assert_eq!(lost.choice_at(rect.origin()), Some(choice));
            assert!(
                rect.origin().x() + rect.size().width()
                    <= lost.frame().origin().x() + lost.frame().size().width()
            );
        }
    }

    #[test]
    fn the_box_is_centred_and_the_buttons_sit_inside_it_from_left_to_right() {
        let prompt = ClosePrompt::new(view());
        let frame = prompt.frame();
        assert_eq!(
            frame.origin().x() * 2 + frame.size().width(),
            1000,
            "{frame:?}"
        );
        let buttons = prompt.buttons();
        assert_eq!(
            buttons
                .iter()
                .map(|&(choice, _)| choice)
                .collect::<Vec<_>>(),
            CloseChoice::ALL
        );
        for pair in buttons.windows(2) {
            assert!(pair[0].1.origin().x() < pair[1].1.origin().x());
        }
        let last = buttons[2].1;
        assert!(
            last.origin().x() + last.size().width() <= frame.origin().x() + frame.size().width()
        );
    }

    #[test]
    fn pressing_a_button_chooses_it_and_elsewhere_chooses_nothing() {
        let prompt = ClosePrompt::new(view());
        for (choice, rect) in prompt.buttons() {
            let middle = PixelPoint::new(
                rect.origin().x() + rect.size().width() / 2,
                rect.origin().y() + rect.size().height() / 2,
            );
            assert_eq!(prompt.choice_at(middle), Some(choice));
        }
        assert_eq!(prompt.choice_at(PixelPoint::new(0, 0)), None);
        let frame = prompt.frame();
        assert_eq!(prompt.choice_at(frame.origin()), None);
    }

    #[test]
    fn the_box_draws_the_question_and_every_label() {
        let commands =
            ClosePrompt::new(view()).paint(crate::theme_state::ThemeState::at(1).palette());
        let texts: Vec<&str> = commands
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Text { text, .. } => Some(text.as_str()),
                DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .collect();
        assert!(texts.contains(&"変えた所が保存されていません。閉じる前に保存しますか？"));
        for label in [
            "保存して閉じる (S)",
            "保存しないで閉じる (D)",
            "やめる (Esc)",
        ] {
            assert!(texts.contains(&label));
        }
    }

    /// 言語を替えると問いとボタンの文言が替わり、ボタンの幅と当たり判定もその文言に合う（ADR 0011・GitHub Issue #782）。
    #[test]
    fn the_language_changes_the_texts_and_the_buttons_follow_their_widths() {
        let japanese = ClosePrompt::new(view());
        let english = japanese.in_language(Language::English);
        let commands = english.paint(crate::theme_state::ThemeState::at(1).palette());
        let texts: Vec<&str> = commands
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Text { text, .. } => Some(text.as_str()),
                DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .collect();
        assert_eq!(
            texts,
            [
                "You have unsaved changes. Save before closing?",
                "Save and close (S)",
                "Close without saving (D)",
                "Cancel (Esc)"
            ]
        );
        // ボタンの幅は文言の幅で決まる（日本語の「保存して閉じる (S)」は 18 桁、英語は 18 桁、やめるは 12 桁）。
        for language in Language::ALL {
            let prompt = japanese.in_language(language);
            for (choice, rect) in prompt.buttons() {
                assert_eq!(
                    rect.size().width(),
                    prompt.button_width(choice),
                    "{language:?}"
                );
                let inside = PixelPoint::new(rect.origin().x() + 1, rect.origin().y() + 1);
                assert_eq!(prompt.choice_at(inside), Some(choice), "{language:?}");
            }
        }
        // 外から変わったときのボタンは別の語。
        let outside = ClosePrompt::outside(view(), true).in_language(Language::Spanish);
        assert_eq!(outside.label(CloseChoice::Save), "Guardar como… (S)");
        assert_eq!(
            outside.label(CloseChoice::Discard),
            "Descartar y recargar (D)"
        );
    }
}
