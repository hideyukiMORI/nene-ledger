//! 文言の表: 日本語の失敗の文と OS の画面の語（ADR 0011 の決定 2）。

use crate::desktop_word::DesktopWord;
use crate::failure_check_word::FailureCheckWord;
use crate::failure_save_word::FailureSaveWord;
use crate::failure_start_word::FailureStartWord;
use crate::failure_word::FailureWord;

/// 失敗の文の語 `word` の日本語の型紙。
pub(crate) const fn text(word: FailureWord) -> &'static str {
    match word {
        FailureWord::Save(word) => save(word),
        FailureWord::Start(word) => start(word),
        FailureWord::Check(word) => check(word),
    }
}

/// 保存と書き出しができなかった理由の文（Windows はメッセージの窓・X11 は端末）。
const fn save(word: FailureSaveWord) -> &'static str {
    match word {
        FailureSaveWord::SourceUnreadable => {
            "ファイルを読めませんでした。ファイルは変えていません（詳細: {0}）"
        }
        FailureSaveWord::WriteFailed => "書き出せませんでした（詳細: {0}）",
        FailureSaveWord::PlanFailed => {
            "保存の準備ができませんでした。ファイルは元のままです（詳細: {0}）"
        }
        FailureSaveWord::NoFileYet => {
            "新しい表にはまだファイルがありません。Ctrl+Shift+S で名前を付けて保存してください"
        }
        FailureSaveWord::Unrepresentable => {
            "「{0}」はファイルの文字コードで表せないので保存できませんでした。ファイルは元のままです"
        }
        FailureSaveWord::ReplaceInterrupted => {
            "保存の途中で、ファイルの入れ替えが止まりました。新しい内容は {0} に残っています"
        }
        FailureSaveWord::ReplaceFailed => {
            "ファイルを入れ替えられませんでした。ファイルは元のままです（詳細: {0}）"
        }
        FailureSaveWord::ChangedOutside => {
            "開いた後にほかのアプリがファイルを変えたので、上書きしませんでした"
        }
        FailureSaveWord::Blocked => {
            "ほかのアプリがファイルを開いているので、保存しませんでした。ファイルは元のままです"
        }
        FailureSaveWord::Cancelled => "保存をやめました。ファイルは元のままです",
        FailureSaveWord::NoSpace => {
            "保存先の空きが足りないので、保存しませんでした（必要 {0} バイト・空き {1} バイト）。ファイルは元のままです"
        }
        FailureSaveWord::UnrepresentableCells => {
            "選んだ文字コードで表せない字のあるセルが {0} 個あるので、書き出しませんでした（最初は {1} 行目の {2} 列目）"
        }
        FailureSaveWord::SameAsSource => {
            "書き出す先が今のファイルと同じなので、書き出しませんでした"
        }
        FailureSaveWord::Other => "保存できませんでした（詳細: {0}）",
    }
}

/// 開く・窓を出すことができなかった理由の文と、開く前の問い（Windows はメッセージの窓・X11 は端末）。
const fn start(word: FailureStartWord) -> &'static str {
    match word {
        FailureStartWord::FileUnreadable => {
            "ファイルを開けませんでした。ファイルは変えていません（詳細: {0}）"
        }
        FailureStartWord::NoSuchTheme => {
            "配色「{0}」はありません（組み込みの 125 の名前から選んでください）"
        }
        FailureStartWord::WindowFailed => {
            "起動できませんでした（窓を開けません）。ファイルは変えていません（詳細: {0}）"
        }
        FailureStartWord::IndexFailed => {
            "ファイルの読み込みを始められませんでした。ファイルは変えていません（詳細: {0}）"
        }
        FailureStartWord::TickerFailed => {
            "起動できませんでした（内部のタイマーを始められません）。ファイルは変えていません（詳細: {0}）"
        }
        FailureStartWord::WindowStopped => "画面の処理が止まったので終了します（詳細: {0}）",
        FailureStartWord::LooksBinary => {
            "{0} は文字のファイルではないようです（NUL のバイトがあります · Excel のブックや画像かもしれません）。\n表として開きますか？（ファイルは変えません）"
        }
        FailureStartWord::SettingsUnreadable => {
            "設定を読めなかったので、既定の設定で開きます（設定のファイルは書き換えません · 詳細: {0}）"
        }
        FailureStartWord::NoSettingsPlace => {
            "設定を置く場所が無いので、この起動で変えた設定は保存されません（詳細: {0}）"
        }
        FailureStartWord::NewWindowFailed => "新しい表の窓を開けませんでした（詳細: {0}）",
        FailureStartWord::ReopenAfterSaveAsFailed => {
            "名前を付けて保存した後に、そのファイルを開けませんでした（詳細: {0}）"
        }
        FailureStartWord::ReopenAfterSaveFailed => {
            "保存した後に、ファイルを開き直せませんでした（詳細: {0}）"
        }
        FailureStartWord::DroppedWindowFailed => {
            "落としたファイル {0} の窓を開けませんでした（詳細: {1}）"
        }
    }
}

/// 文字コードの問題の一覧の検査ができなかった理由の文（一覧の段に出す）。
const fn check(word: FailureCheckWord) -> &'static str {
    match word {
        FailureCheckWord::NumberExhausted => {
            "検査を始められませんでした。アプリを開き直してください"
        }
        FailureCheckWord::Cancelled => "検査をやめました",
        FailureCheckWord::SourceChanged => {
            "ファイルが外で変わりました。F5 で読み直してから、もう一度検査してください"
        }
        FailureCheckWord::NotStarted => {
            "検査を始められませんでした。一覧を開き直してください（詳細: {0}）"
        }
        FailureCheckWord::Incomplete => "検査を終えられませんでした。一覧を開き直してください",
        FailureCheckWord::SourceUnreadableReopen => {
            "ファイルを読めませんでした。一覧を開き直してください"
        }
        FailureCheckWord::RowTooLong => {
            "{0} 行目が長すぎて読めないので、全体を検査できませんでした"
        }
        FailureCheckWord::SourceUnreadableReload => {
            "ファイルを読めませんでした。F5 で読み直してから、もう一度検査してください"
        }
        FailureCheckWord::ValuesFailed => "表の値を検査できませんでした。一覧を開き直してください",
        FailureCheckWord::TableChanged => "検査の間に表が変わりました。一覧を開き直してください",
        FailureCheckWord::RowUnreadable => {
            "行を読めませんでした。F5 で読み直してから、もう一度検査してください（詳細: {0}）"
        }
    }
}

/// OS の画面（ファイルを選ぶ画面）に渡す語と、まだファイルの無い表の名前。
pub(crate) const fn desktop(word: DesktopWord) -> &'static str {
    match word {
        DesktopWord::ChecksSaveTitle => "規則を新しいファイルに保存",
        DesktopWord::ChecksOpenTitle => "検査規則を読み込む",
        DesktopWord::FilterChecks => "検査規則",
        DesktopWord::RunRecordOpenTitle => "比べる実行の記録を選ぶ",
        DesktopWord::RecipeOpenTitle => "当てる手順のファイルを選ぶ",
        DesktopWord::RecipeSaveTitle => "手順を新しいファイルに保存",
        DesktopWord::FilterRecipes => "手順",
        DesktopWord::FilterRunRecords => "実行の記録",
        DesktopWord::OpenTitle => "開くファイルを選ぶ — NeNe Ledger",
        DesktopWord::SaveAsTitle => "名前を付けて保存 — NeNe Ledger",
        DesktopWord::ExportTitle => "書き出す先を選ぶ — NeNe Ledger",
        DesktopWord::FilterTables => "CSV・TSV・テキスト",
        DesktopWord::FilterTsvText => "TSV・テキスト",
        DesktopWord::FilterAll => "すべてのファイル",
        DesktopWord::Untitled => "無題",
        DesktopWord::ExportSuffix => "書き出し",
        DesktopWord::FormulaExportTitle => "式を書き出す先を選ぶ — NeNe Ledger",
        DesktopWord::FormulaImportTitle => "読み込む式のファイルを選ぶ — NeNe Ledger",
        DesktopWord::FilterFormulas => "式のファイル",
    }
}
