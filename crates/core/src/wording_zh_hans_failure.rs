//! 文言の表: 簡体字の中国語の失敗の文と OS の画面の語（ADR 0011 の決定 2）。

use crate::desktop_word::DesktopWord;
use crate::failure_check_word::FailureCheckWord;
use crate::failure_save_word::FailureSaveWord;
use crate::failure_start_word::FailureStartWord;
use crate::failure_word::FailureWord;

/// 失敗の文の語 `word` の簡体字の中国語の型紙。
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
        FailureSaveWord::SourceUnreadable => "无法读取文件。文件未被更改（详细信息：{0}）",
        FailureSaveWord::WriteFailed => "无法写出（详细信息：{0}）",
        FailureSaveWord::PlanFailed => "无法准备保存。文件保持原样（详细信息：{0}）",
        FailureSaveWord::NoFileYet => "新表格还没有文件。请按 Ctrl+Shift+S 另存为",
        FailureSaveWord::Unrepresentable => {
            "“{0}”无法用文件的字符编码表示，因此无法保存。文件保持原样"
        }
        FailureSaveWord::ReplaceInterrupted => "替换文件时中途停止。新内容保留在 {0}",
        FailureSaveWord::ReplaceFailed => "无法替换文件。文件保持原样（详细信息：{0}）",
        FailureSaveWord::ChangedOutside => "文件在打开后已被其他应用更改，因此未覆盖",
        FailureSaveWord::Blocked => "其他应用正在使用此文件，因此没有保存。文件保持原样",
        FailureSaveWord::Cancelled => "已取消保存。文件保持原样",
        FailureSaveWord::NoSpace => {
            "保存位置的可用空间不足，因此没有保存（需要 {0} 字节，可用 {1} 字节）。文件保持原样"
        }
        FailureSaveWord::UnrepresentableCells => {
            "有 {0} 个单元格包含所选字符编码无法表示的字符，因此没有导出（第一个在第 {1} 行第 {2} 列）"
        }
        FailureSaveWord::SameAsSource => "导出位置与当前文件相同，因此没有导出",
        FailureSaveWord::Other => "无法保存（详细信息：{0}）",
    }
}

/// 開く・窓を出すことができなかった理由の文と、開く前の問い（Windows はメッセージの窓・X11 は端末）。
const fn start(word: FailureStartWord) -> &'static str {
    match word {
        FailureStartWord::FileUnreadable => "无法打开文件。文件未被更改（详细信息：{0}）",
        FailureStartWord::NoSuchTheme => "没有名为“{0}”的配色（请从 125 个内置名称中选择）",
        FailureStartWord::WindowFailed => "无法启动（无法打开窗口）。文件未被更改（详细信息：{0}）",
        FailureStartWord::IndexFailed => "无法开始读取文件。文件未被更改（详细信息：{0}）",
        FailureStartWord::TickerFailed => {
            "无法启动（无法启动内部计时器）。文件未被更改（详细信息：{0}）"
        }
        FailureStartWord::WindowStopped => "窗口处理已停止，应用即将退出（详细信息：{0}）",
        FailureStartWord::LooksBinary => {
            "{0} 似乎不是文本文件（包含 NUL 字节 · 可能是 Excel 工作簿或图片）。\n仍要作为表格打开吗？（不会更改文件）"
        }
        FailureStartWord::SettingsUnreadable => {
            "无法读取设置，因此使用默认设置打开（不会改写设置文件 · 详细信息：{0}）"
        }
        FailureStartWord::NoSettingsPlace => {
            "没有存放设置的位置，因此本次运行中更改的设置不会保存（详细信息：{0}）"
        }
        FailureStartWord::NewWindowFailed => "无法为新表格打开窗口：{0}",
        FailureStartWord::ReopenAfterSaveAsFailed => "另存为之后无法打开该文件：{0}",
        FailureStartWord::ReopenAfterSaveFailed => "保存之后无法重新打开文件：{0}",
        FailureStartWord::DroppedWindowFailed => "无法为拖入的文件打开窗口：{0}：{1}",
    }
}

/// 文字コードの問題の一覧の検査ができなかった理由の文（一覧の段に出す）。
const fn check(word: FailureCheckWord) -> &'static str {
    match word {
        FailureCheckWord::NumberExhausted => "无法开始检查。请重新启动应用",
        FailureCheckWord::Cancelled => "已取消检查",
        FailureCheckWord::SourceChanged => "文件已在应用之外被更改。请按 F5 重新读取后再检查",
        FailureCheckWord::NotStarted => "无法开始检查。请重新打开列表（详细信息：{0}）",
        FailureCheckWord::Incomplete => "无法完成检查。请重新打开列表",
        FailureCheckWord::SourceUnreadableReopen => "无法读取文件。请重新打开列表",
        FailureCheckWord::RowTooLong => "第 {0} 行太长，无法读取，因此无法检查整个文件",
        FailureCheckWord::SourceUnreadableReload => "无法读取文件。请按 F5 重新读取后再检查",
        FailureCheckWord::ValuesFailed => "无法检查表格中的值。请重新打开列表",
        FailureCheckWord::TableChanged => "检查期间表格发生了变化。请重新打开列表",
        FailureCheckWord::RowUnreadable => "无法读取行。请按 F5 重新读取后再检查（详细信息：{0}）",
    }
}

/// OS の画面（ファイルを選ぶ画面）に渡す語と、まだファイルの無い表の名前。
pub(crate) const fn desktop(word: DesktopWord) -> &'static str {
    match word {
        DesktopWord::ChecksSaveTitle => "将检查规则另存为新文件",
        DesktopWord::ChecksOpenTitle => "打开检查规则",
        DesktopWord::FilterChecks => "检查规则",
        DesktopWord::RunRecordOpenTitle => "选择要比较的运行记录",
        DesktopWord::RecipeOpenTitle => "选择要应用的步骤文件",
        DesktopWord::RecipeSaveTitle => "将步骤保存到新文件",
        DesktopWord::FilterRecipes => "步骤",
        DesktopWord::FilterRunRecords => "运行记录",
        DesktopWord::OpenTitle => "打开 — NeNe Ledger",
        DesktopWord::SaveAsTitle => "另存为 — NeNe Ledger",
        DesktopWord::ExportTitle => "导出到 — NeNe Ledger",
        DesktopWord::FilterTables => "CSV、TSV 和文本",
        DesktopWord::FilterTsvText => "TSV 和文本",
        DesktopWord::FilterAll => "所有文件",
        DesktopWord::Untitled => "无标题",
        DesktopWord::ExportSuffix => "导出",
        DesktopWord::FormulaExportTitle => "公式导出到 — NeNe Ledger",
        DesktopWord::FormulaImportTitle => "选择要导入的公式文件 — NeNe Ledger",
        DesktopWord::FilterFormulas => "公式文件",
    }
}
