//! 文言の表: 繁体字の中国語の失敗の文と OS の画面の語（ADR 0011 の決定 2）。

use crate::desktop_word::DesktopWord;
use crate::failure_check_word::FailureCheckWord;
use crate::failure_save_word::FailureSaveWord;
use crate::failure_start_word::FailureStartWord;
use crate::failure_word::FailureWord;

/// 失敗の文の語 `word` の繁体字の中国語の型紙。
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
        FailureSaveWord::SourceUnreadable => "無法讀取檔案。檔案未遭變更（詳細資訊：{0}）",
        FailureSaveWord::WriteFailed => "無法寫出（詳細資訊：{0}）",
        FailureSaveWord::PlanFailed => "無法準備儲存。檔案保持原樣（詳細資訊：{0}）",
        FailureSaveWord::NoFileYet => "新表格尚無檔案。請按 Ctrl+Shift+S 另存新檔",
        FailureSaveWord::Unrepresentable => {
            "「{0}」無法以檔案的編碼表示，因此無法儲存。檔案保持原樣"
        }
        FailureSaveWord::ReplaceInterrupted => "取代檔案的過程中途停止。新內容保留在 {0}",
        FailureSaveWord::ReplaceFailed => "無法取代檔案。檔案保持原樣（詳細資訊：{0}）",
        FailureSaveWord::ChangedOutside => "開啟之後其他應用程式變更了檔案，因此未覆寫",
        FailureSaveWord::Blocked => "其他應用程式已開啟此檔案，因此未儲存。檔案保持原樣",
        FailureSaveWord::Cancelled => "已取消儲存。檔案保持原樣",
        FailureSaveWord::NoSpace => {
            "儲存位置的可用空間不足，因此未儲存（需要 {0} 位元組，可用 {1} 位元組）。檔案保持原樣"
        }
        FailureSaveWord::UnrepresentableCells => {
            "有 {0} 個儲存格包含所選編碼無法表示的字元，因此未匯出（第一個在第 {1} 列第 {2} 欄）"
        }
        FailureSaveWord::SameAsSource => "匯出位置與目前的檔案相同，因此未匯出",
        FailureSaveWord::Other => "無法儲存（詳細資訊：{0}）",
    }
}

/// 開く・窓を出すことができなかった理由の文と、開く前の問い（Windows はメッセージの窓・X11 は端末）。
const fn start(word: FailureStartWord) -> &'static str {
    match word {
        FailureStartWord::FileUnreadable => "無法開啟檔案。檔案未遭變更（詳細資訊：{0}）",
        FailureStartWord::NoSuchTheme => "沒有名為「{0}」的配色（請從 125 個內建名稱中選擇）",
        FailureStartWord::WindowFailed => "無法啟動（無法開啟視窗）。檔案未遭變更（詳細資訊：{0}）",
        FailureStartWord::IndexFailed => "無法開始讀取檔案。檔案未遭變更（詳細資訊：{0}）",
        FailureStartWord::TickerFailed => {
            "無法啟動（無法啟動內部計時器）。檔案未遭變更（詳細資訊：{0}）"
        }
        FailureStartWord::WindowStopped => "視窗處理已停止，應用程式即將結束（詳細資訊：{0}）",
        FailureStartWord::LooksBinary => {
            "{0} 似乎不是文字檔案（包含 NUL 位元組 · 可能是 Excel 活頁簿或圖片）。\n仍要以表格開啟嗎？（不會變更檔案）"
        }
        FailureStartWord::SettingsUnreadable => {
            "無法讀取設定，因此以預設設定開啟（不會改寫設定檔 · 詳細資訊：{0}）"
        }
        FailureStartWord::NoSettingsPlace => {
            "沒有存放設定的位置，因此本次執行中變更的設定不會儲存（詳細資訊：{0}）"
        }
        FailureStartWord::NewWindowFailed => "無法為新表格開啟視窗：{0}",
        FailureStartWord::ReopenAfterSaveAsFailed => "另存新檔之後無法開啟該檔案：{0}",
        FailureStartWord::ReopenAfterSaveFailed => "儲存之後無法重新開啟檔案：{0}",
        FailureStartWord::DroppedWindowFailed => "無法為拖入的檔案開啟視窗：{0}：{1}",
    }
}

/// 文字コードの問題の一覧の検査ができなかった理由の文（一覧の段に出す）。
const fn check(word: FailureCheckWord) -> &'static str {
    match word {
        FailureCheckWord::NumberExhausted => "無法開始檢查。請重新啟動應用程式",
        FailureCheckWord::Cancelled => "已取消檢查",
        FailureCheckWord::SourceChanged => "檔案已在應用程式之外遭到變更。請按 F5 重新讀取後再檢查",
        FailureCheckWord::NotStarted => "無法開始檢查。請重新開啟清單（詳細資訊：{0}）",
        FailureCheckWord::Incomplete => "無法完成檢查。請重新開啟清單",
        FailureCheckWord::SourceUnreadableReopen => "無法讀取檔案。請重新開啟清單",
        FailureCheckWord::RowTooLong => "第 {0} 列太長，無法讀取，因此無法檢查整個檔案",
        FailureCheckWord::SourceUnreadableReload => "無法讀取檔案。請按 F5 重新讀取後再檢查",
        FailureCheckWord::ValuesFailed => "無法檢查表格中的值。請重新開啟清單",
        FailureCheckWord::TableChanged => "檢查期間表格發生了變化。請重新開啟清單",
        FailureCheckWord::RowUnreadable => "無法讀取列。請按 F5 重新讀取後再檢查（詳細資訊：{0}）",
    }
}

/// OS の画面（ファイルを選ぶ画面）に渡す語と、まだファイルの無い表の名前。
pub(crate) const fn desktop(word: DesktopWord) -> &'static str {
    match word {
        DesktopWord::ChecksSaveTitle => "將檢查規則另存為新檔案",
        DesktopWord::ChecksOpenTitle => "開啟檢查規則",
        DesktopWord::FilterChecks => "檢查規則",
        DesktopWord::RunRecordOpenTitle => "選擇要比較的執行記錄",
        DesktopWord::RecipeOpenTitle => "選擇要套用的步驟檔案",
        DesktopWord::RecipeSaveTitle => "將步驟儲存到新檔案",
        DesktopWord::FilterRecipes => "步驟",
        DesktopWord::FilterRunRecords => "執行記錄",
        DesktopWord::OpenTitle => "開啟 — NeNe Ledger",
        DesktopWord::SaveAsTitle => "另存新檔 — NeNe Ledger",
        DesktopWord::ExportTitle => "匯出至 — NeNe Ledger",
        DesktopWord::FilterTables => "CSV、TSV 和文字",
        DesktopWord::FilterTsvText => "TSV 和文字",
        DesktopWord::FilterAll => "所有檔案",
        DesktopWord::Untitled => "未命名",
        DesktopWord::ExportSuffix => "匯出",
        DesktopWord::FormulaExportTitle => "公式匯出至 — NeNe Ledger",
        DesktopWord::FormulaImportTitle => "選擇要匯入的公式檔案 — NeNe Ledger",
        DesktopWord::FilterFormulas => "公式檔案",
    }
}
