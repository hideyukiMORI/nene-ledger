//! 設定。

use nene_ledger_core::find_options::FindOptions;
use nene_ledger_core::language_choice::LanguageChoice;
use nene_ledger_core::theme_choice::ThemeChoice;

use crate::client_bands::DETAIL_LINES;
use crate::detail_pane::DetailPane;
use crate::focus_motion::{FOCUS_TIME, MAX_FOCUS_TIME, MIN_FOCUS_TIME};
use crate::zoom_level::ZoomLevel;

/// 起動をまたいで残す設定（ARC-009）。配色の希望・表と詳細ペインの文字の大きさ・詳細ペインの開閉・検索の条件
/// （ADR 0030 の決定 3・GitHub Issue #213）。
/// 形（`settings_file`）と読み書き（アダプタ）は別に持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    theme: ThemeChoice,
    zoom: ZoomLevel,
    detail: DetailPane,
    find: FindOptions,
    /// 詳細ペインの本文の行の数（境の線で変える・GitHub Issue #452）。
    detail_lines: u32,
    language: LanguageChoice,
    /// カーソルの枠の動きを見せるか（ADR 0045）。
    focus_motion: bool,
    /// カーソルの枠の動きの時間（ミリ秒・ADR 0045）。
    focus_time: u32,
}

impl Settings {
    /// 初めて起動したときの設定。配色は OS の明暗に従い、文字は 100%、詳細ペインは開く。検索の条件は既定（ADR 0030 の
    /// 決定 3）。
    #[must_use]
    pub fn initial() -> Self {
        Self {
            theme: ThemeChoice::System,
            zoom: ZoomLevel::hundred(),
            detail: DetailPane::Open,
            find: FindOptions::standard(),
            detail_lines: DETAIL_LINES,
            language: LanguageChoice::System,
            focus_motion: false,
            focus_time: FOCUS_TIME,
        }
    }

    /// 配色の希望。
    #[must_use]
    pub fn theme(self) -> ThemeChoice {
        self.theme
    }

    /// 文字の大きさ。
    #[must_use]
    pub fn zoom(self) -> ZoomLevel {
        self.zoom
    }

    /// 詳細ペインの開閉。
    #[must_use]
    pub fn detail(self) -> DetailPane {
        self.detail
    }

    /// 検索の条件。
    #[must_use]
    pub fn find(self) -> FindOptions {
        self.find
    }

    /// 検索の条件を替えた設定。
    #[must_use]
    pub fn with_find(self, find: FindOptions) -> Self {
        Self { find, ..self }
    }

    /// 配色の希望を替えた設定。
    #[must_use]
    pub fn with_theme(self, theme: ThemeChoice) -> Self {
        Self { theme, ..self }
    }

    /// 文字の大きさを替えた設定。
    #[must_use]
    pub fn with_zoom(self, zoom: ZoomLevel) -> Self {
        Self { zoom, ..self }
    }

    /// 詳細ペインの本文の行の数を替えた設定（GitHub Issue #452）。
    #[must_use]
    pub fn with_detail_lines(self, detail_lines: u32) -> Self {
        Self {
            detail_lines,
            ..self
        }
    }

    /// 詳細ペインの本文の行の数（GitHub Issue #452）。
    #[must_use]
    pub fn detail_lines(self) -> u32 {
        self.detail_lines
    }

    /// 詳細ペインの開閉を替えた設定。
    #[must_use]
    pub fn with_detail(self, detail: DetailPane) -> Self {
        Self { detail, ..self }
    }

    /// カーソルの枠の動きを見せるか（初期値は見せない・ADR 0045）。
    #[must_use]
    pub fn focus_motion(self) -> bool {
        self.focus_motion
    }

    /// カーソルの枠の動きを見せるかを替えた設定。
    #[must_use]
    pub fn with_focus_motion(self, focus_motion: bool) -> Self {
        Self {
            focus_motion,
            ..self
        }
    }

    /// カーソルの枠の動きの時間（ミリ秒・ADR 0045）。
    #[must_use]
    pub fn focus_time(self) -> u32 {
        self.focus_time
    }

    /// カーソルの枠の動きの時間を替えた設定（下限と上限に収める）。
    #[must_use]
    pub fn with_focus_time(self, focus_time: u32) -> Self {
        Self {
            focus_time: focus_time.clamp(MIN_FOCUS_TIME, MAX_FOCUS_TIME),
            ..self
        }
    }

    /// 見せるなら、カーソルの枠の動きの時間（ミリ秒）。見せないなら `None`。
    #[must_use]
    pub fn focus_duration(self) -> Option<u32> {
        self.focus_motion.then_some(self.focus_time)
    }

    /// 表示言語の希望（ADR 0011 の決定 3）。初期値は OS に従う。
    #[must_use]
    pub fn language(self) -> LanguageChoice {
        self.language
    }

    /// 表示言語の希望を替えた設定。
    #[must_use]
    pub fn with_language(self, language: LanguageChoice) -> Self {
        Self { language, ..self }
    }
}
