//! 文言の表: 繁體中文の知らせ（操作の結果・状態の行の右側）（ADR 0011 の決定 2）。

use crate::notice_columns_word::NoticeColumnsWord;
use crate::notice_copy_word::NoticeCopyWord;
use crate::notice_edit_word::NoticeEditWord;
use crate::notice_export_word::NoticeExportWord;
use crate::notice_find_word::NoticeFindWord;
use crate::notice_outside_word::NoticeOutsideWord;
use crate::notice_paste_word::NoticePasteWord;
use crate::notice_reading_word::NoticeReadingWord;
use crate::notice_replace_word::NoticeReplaceWord;
use crate::notice_rows_word::NoticeRowsWord;
use crate::notice_save_problem_word::NoticeSaveProblemWord;
use crate::notice_save_word::NoticeSaveWord;
use crate::notice_sheet_word::NoticeSheetWord;
use crate::notice_totals_word::NoticeTotalsWord;
use crate::notice_view_word::NoticeViewWord;
use crate::notice_word::NoticeWord;

/// 語 `word` の繁體中文の型紙。
pub(crate) const fn text(word: NoticeWord) -> &'static str {
    match word {
        NoticeWord::SettingsUnsaved => "無法儲存設定（僅在本次執行中有效）",
        NoticeWord::Find(word) => find(word),
        NoticeWord::Replace(word) => replace(word),
        NoticeWord::Paste(word) => paste(word),
        NoticeWord::Copy(word) => copy(word),
        NoticeWord::View(word) => view(word),
        NoticeWord::Edit(word) => edit(word),
        NoticeWord::Save(word) => save(word),
        NoticeWord::SaveProblem(word) => save_problem(word),
        NoticeWord::Reading(word) => reading(word),
        NoticeWord::Rows(word) => rows(word),
        NoticeWord::Columns(word) => columns(word),
        NoticeWord::Outside(word) => outside(word),
        NoticeWord::Export(word) => export(word),
        NoticeWord::Totals(word) => totals(word),
        NoticeWord::Sheet(word) => sheet(word),
    }
}

/// 探した結果の知らせ。
const fn find(word: NoticeFindWord) -> &'static str {
    match word {
        NoticeFindWord::HeaderProblemAt => "標題第 {0} 列有問題（按 F8 到下一個）",
        NoticeFindWord::Wrapped => "已尋找到表格盡頭，並從另一端繼續尋找後找到",
        NoticeFindWord::NotFound => "找不到",
        NoticeFindWord::Stopped => "已停止尋找",
        NoticeFindWord::Failed => "無法讀取檔案，已停止尋找",
        NoticeFindWord::NothingToRepeat => "沒有可繼續尋找的內容（按 Ctrl+F 尋找）",
        NoticeFindWord::BrokenPattern => {
            "無法解析規則運算式，未進行尋找（按 Alt+R 改為依字面尋找）"
        }
        NoticeFindWord::EditedStructure => "有未儲存的變更。儲存後將重新檢查",
        NoticeFindWord::NoRagged => "找不到符合的列",
        NoticeFindWord::NoShape => "無法確定標題的欄數，因此無法比較欄數",
        NoticeFindWord::NoUnclosedQuote => "尚未發現未閉合的引號（索引建立完成後才能確定）",
    }
}

/// 置き換えた結果の知らせ。
const fn replace(word: NoticeReplaceWord) -> &'static str {
    match word {
        NoticeReplaceWord::Replaced => "已取代 {0} 個儲存格{1}（按 Ctrl+Z 復原）",
        NoticeReplaceWord::NothingToReplace => "沒有可取代的儲存格{0}",
        NoticeReplaceWord::TooMany => "超過 100 萬個儲存格，未進行取代（請縮小範圍或條件）",
        NoticeReplaceWord::Changed => "計算期間表格已變更，未進行取代（請重新計算）",
        NoticeReplaceWord::Stopped => "已停止取代",
        NoticeReplaceWord::Failed => "無法讀取檔案，已停止取代",
        NoticeReplaceWord::SkippedNote => "，已略過在 1 MiB 處截斷的 {0} 列，因為看不到完整的值",
    }
}

/// 貼り付けと切り取りの知らせ。
const fn paste(word: NoticePasteWord) -> &'static str {
    match word {
        NoticePasteWord::Cut => "已剪下 {0} 列 × {1} 欄（貼上前保留原內容 · 按 Esc 取消）",
        NoticePasteWord::Unread => "無法從檔案讀取貼上位置的列，未進行貼上",
        NoticePasteWord::CutManyRanges => "無法剪下不相連的範圍（請選取一個範圍）",
        NoticePasteWord::TooLarge => "貼上的內容過大，未進行貼上（最多 100 萬個儲存格、64 MiB）",
        NoticePasteWord::AwaitIndex => {
            "貼上可能會超出表格結尾，請在列數計算完成後再貼上（目前只計算到可見的部分）"
        }
        NoticePasteWord::Pasted => "已貼上 {0} 列 × {1} 欄",
        NoticePasteWord::Moved => "已移動 {0} 列 × {1} 欄",
        NoticePasteWord::AddedColumns => "{0}（已新增 {1} 欄）",
        NoticePasteWord::AddedRows => "{0}（已新增 {1} 列）",
        NoticePasteWord::AddedBoth => "{0}（已新增 {1} 列和 {2} 欄）",
    }
}

/// コピーの知らせ。
const fn copy(word: NoticeCopyWord) -> &'static str {
    match word {
        NoticeCopyWord::Copied => "已複製 {0} 列 × {1} 欄",
        NoticeCopyWord::CopiedCut => "已複製 {0} 列 × {1} 欄（其中 {2} 列的值在 1 MiB 處被截斷）",
        NoticeCopyWord::TooLarge => "選取的範圍過大，未進行複製",
        NoticeCopyWord::LooksBinary => "這似乎不是文字檔（含有 NUL 位元組）",
        NoticeCopyWord::RangesNotAligned => "不相連的範圍只有在列或欄對齊時才能複製",
        NoticeCopyWord::AwaitsIndex => "請等到檔案結尾的列數計算完成後再複製（正在建立索引）",
        NoticeCopyWord::Failed => "無法複製到剪貼簿",
        NoticeCopyWord::Nothing => "沒有可複製的列",
    }
}

/// 表示と窓の知らせ。
const fn view(word: NoticeViewWord) -> &'static str {
    match word {
        NoticeViewWord::Zoom => "文字大小 {0}%",
        NoticeViewWord::FocusMotionOn => "游標動畫：開",
        NoticeViewWord::FocusMotionOff => "游標動畫：關",
        NoticeViewWord::Theme => "配色 {0}（{1} / {2}）",
        NoticeViewWord::FrozenOff => "已取消凍結欄",
        NoticeViewWord::Frozen => "已凍結左側 {0} 欄（水平捲動時保持顯示）",
        NoticeViewWord::NewWindowFailed => "無法開啟新表格的視窗",
        NoticeViewWord::DropInPane => "將檔案拖放到此視窗，在另一個窗格中開啟",
        NoticeViewWord::NoFileChooser => {
            "此處無法顯示選擇檔案的畫面。請將要開啟的檔案拖放到視窗，或在啟動時指定"
        }
    }
}

/// 編集と読み取り専用の知らせ。
const fn edit(word: NoticeEditWord) -> &'static str {
    match word {
        NoticeEditWord::Undone => "已復原（{0} 個儲存格）",
        NoticeEditWord::Redone => "已重做（{0} 個儲存格）",
        NoticeEditWord::NothingToUndo => "沒有可復原的操作",
        NoticeEditWord::NothingToRedo => "沒有可重做的操作",
        NoticeEditWord::CutRecord => {
            "無法修改在 1 MiB 處截斷的列中的儲存格（讀不到整列，儲存時無法還原）"
        }
        NoticeEditWord::MissingCell => "這一列沒有此欄的儲存格",
        NoticeEditWord::NoHeaderToRename => {
            "沒有標題列，無法修改欄名（可在命令選擇區的「選擇標題列…」中指定）"
        }
        NoticeEditWord::TrimNoShape => "無法確定標題的欄數，因此無法比較多餘的儲存格",
        NoticeEditWord::TrimNone => "這一列沒有超出標題的儲存格",
        NoticeEditWord::Trimmed => {
            "已刪除超出標題的 {0} 個儲存格（按 Ctrl+Z 復原 · 儲存後該列會變短）"
        }
        NoticeEditWord::ReadOnlyOn => "已設為唯讀（不執行變更表格的操作）",
        NoticeEditWord::ReadOnlyOff => "已取消唯讀",
        NoticeEditWord::ReadOnlyRefused => {
            "目前為唯讀。若要修改，請按 Ctrl+Shift+P 執行「切換唯讀」"
        }
        NoticeEditWord::OpenedLocked => "其他應用程式（如 Excel）已開啟此檔案，因此以唯讀方式開啟",
        NoticeEditWord::OpenedDenied => "沒有寫入權限，因此以唯讀方式開啟",
    }
}

/// 保存の知らせ。
const fn save(word: NoticeSaveWord) -> &'static str {
    match word {
        NoticeSaveWord::NothingToSave => "沒有變更，未進行儲存",
        NoticeSaveWord::StillSaving => "正在儲存。完成之前無法修改",
        NoticeSaveWord::ReopenFailed => "已儲存。但無法重新開啟，顯示仍是儲存之前的內容",
        NoticeSaveWord::Saved => "已儲存（{0} 個儲存格 · 維持 {1}）",
        NoticeSaveWord::SavedArranged => "已儲存（{0} 個儲存格 · 列和欄的順序也已儲存 · 維持 {1}）",
        NoticeSaveWord::SavedPlain => "已儲存",
        NoticeSaveWord::Unrepresentable => {
            "{0} 的「{1}」U+{2} 無法以 {3} 表示，因此無法儲存（修改後按 Ctrl+S · 已修改的值仍保留）"
        }
        NoticeSaveWord::UnrepresentableMany => {
            "{0} 的「{1}」U+{2} 無法以 {3} 表示，因此無法儲存（含此字元的儲存格 {4} · 修改後按 Ctrl+S · 已修改的值仍保留）"
        }
    }
}

/// 保存できなかった理由の知らせ。
const fn save_problem(word: NoticeSaveProblemWord) -> &'static str {
    match word {
        NoticeSaveProblemWord::ChangedOutside => "開啟之後其他應用程式變更了檔案，因此未覆寫",
        NoticeSaveProblemWord::Locked => "其他應用程式已開啟此檔案，因此無法儲存",
        NoticeSaveProblemWord::Unrepresentable => "「{0}」無法以檔案的編碼表示，因此無法儲存",
        NoticeSaveProblemWord::HardLinked => "檔案帶有永久連結，因此未儲存",
        NoticeSaveProblemWord::NoSpace => {
            "儲存位置的可用空間不足，因此未儲存（需要 {0}，可用 {1}）"
        }
        NoticeSaveProblemWord::Interrupted => {
            "取代檔案的過程中途停止。新內容保留在同一資料夾的 .nene-ledger-*.tmp 中"
        }
        NoticeSaveProblemWord::Unplannable => "無法讀取已修改的列，因此無法儲存",
        NoticeSaveProblemWord::Cancelled => "已取消儲存。檔案保持原樣",
        NoticeSaveProblemWord::Untitled => "新表格尚無檔案。請按 Ctrl+Shift+S 另存新檔",
        NoticeSaveProblemWord::Other => "無法儲存",
        NoticeSaveProblemWord::Kept => "{0}（已修改的值仍保留）",
        NoticeSaveProblemWord::KeptLocked => {
            "{0}（已修改的值仍保留 · 關閉後按 Ctrl+S · 另存新檔按 Ctrl+Shift+S）"
        }
        NoticeSaveProblemWord::Bytes => "{0} 位元組",
    }
}

/// 読み方と判別の知らせ。
const fn reading(word: NoticeReadingWord) -> &'static str {
    match word {
        NoticeReadingWord::NeedsFile => "新表格無法變更讀取方式（請先另存新檔）",
        NoticeReadingWord::NeedsSave => "有變更時無法變更讀取方式（請先按 Ctrl+S 儲存）",
        NoticeReadingWord::MemoryChanged => {
            "原始檔案已變更，因此未使用記住的讀取方式，改為自動偵測"
        }
        NoticeReadingWord::MemoryUnavailable => {
            "無法讀取記住的讀取方式，因此改為自動偵測（不變更設定）"
        }
        NoticeReadingWord::MemoryUnsaved => "無法記住讀取方式（對表格的操作已完成）",
        NoticeReadingWord::BothUnsure => {
            "編碼和格式不確定（以 {0} 開啟）· Ctrl+Shift+P →「編碼」/「偵測」"
        }
        NoticeReadingWord::EncodingUnsure => {
            "編碼不確定（以 {0} 開啟）· 按 Ctrl+Shift+P →「編碼」重新選擇"
        }
        NoticeReadingWord::QuotingUnsure => {
            "{0}已確定。引號的讀取方式無法確定（以 {1} 開啟，也可能是 {2}）· 重新選擇請按 Ctrl+Shift+P →「偵測」"
        }
        NoticeReadingWord::DialectUnsureRival => {
            "格式偵測結果不確定（以 {0} 開啟，也可能是 {1}）· 重新選擇請按 Ctrl+Shift+P →「偵測」"
        }
        NoticeReadingWord::DialectUnsure => {
            "格式偵測結果不確定（以 {0} 開啟）· 重新選擇請按 Ctrl+Shift+P →「偵測」"
        }
        NoticeReadingWord::DialectName => "{0}、{1}",
    }
}

/// 行の足し消しの知らせ。
const fn rows(word: NoticeRowsWord) -> &'static str {
    match word {
        NoticeRowsWord::Inserted => "已新增 {0} 列",
        NoticeRowsWord::Duplicated => "已複製出 {0} 列（按 Ctrl+Z 復原）",
        NoticeRowsWord::Moved => "已移動 {0} 列（按 Ctrl+Z 復原）",
        NoticeRowsWord::Removed => "已刪除 {0} 列（按 Ctrl+Z 復原）",
        NoticeRowsWord::Undone => "已復原（{0} 列）",
        NoticeRowsWord::Redone => "已重做（{0} 列）",
        NoticeRowsWord::Unread => "無法讀取列，已中止操作",
        NoticeRowsWord::TooMany => "列數過多，無法執行此操作（最多 {0} 列）",
        NoticeRowsWord::AwaitIndex => "表格結尾要在列數確定後才能操作（正在建立索引）",
    }
}

/// 列の足し消しの知らせ。
const fn columns(word: NoticeColumnsWord) -> &'static str {
    match word {
        NoticeColumnsWord::FormulaRewritten => "已重寫公式欄（{0} 列 · Ctrl+Z 復原）",
        NoticeColumnsWord::FormulaReason => "{0} {1}",
        NoticeColumnsWord::FormulaNameTaken => "已有同名的欄（請換一個名稱）",
        NoticeColumnsWord::FormulaText => "公式：{0}",
        NoticeColumnsWord::FormulaWritten => "已在右側新增公式欄（{0} 列 · Ctrl+Z 復原）",
        NoticeColumnsWord::FormulaBlank => "結果為空 {0} 列（{1}）",
        NoticeColumnsWord::FormulaPercent => "將 % 讀作數字 {0} 列",
        NoticeColumnsWord::UnreadableFormula => "無法讀取公式（請看輸入框下方的說明）",
        NoticeColumnsWord::Inserted => "已新增 {0} 欄",
        NoticeColumnsWord::Removed => "已刪除 {0} 欄（按 Ctrl+Z 復原）",
        NoticeColumnsWord::Undone => "已復原（{0} 欄）",
        NoticeColumnsWord::Redone => "已重做（{0} 欄）",
        NoticeColumnsWord::Reordered => {
            "調換過的欄不相鄰，無法新增或刪除欄（請先「還原欄的順序」）"
        }
        NoticeColumnsWord::KeepOne => "無法刪除所有的欄",
        NoticeColumnsWord::Moved => "已移動 {0} 欄（按 Ctrl+Z 復原）",
        NoticeColumnsWord::Duplicated => "已複製出 {0} 欄（按 Ctrl+Z 復原）",
        NoticeColumnsWord::FormulaAwaitIndex => "索引完成後可使用計算欄",
        NoticeColumnsWord::FormulaView => "請取消排序與篩選並顯示所有列，再使用計算欄",
        NoticeColumnsWord::FormulaLimit => "計算欄最多支援 {1} 列，含標題與前言共 {0} 列",
        NoticeColumnsWord::AwaitIndex => {
            "欄的複製、分割、合併要在列數確定後才能進行（正在建立索引）"
        }
        NoticeColumnsWord::Split => {
            "已分割欄，並在右側新增了 {0} 欄（原來的欄仍保留 · 按 Ctrl+Z 復原）"
        }
        NoticeColumnsWord::Joined => {
            "已合併 {0} 欄，並在右側新增了 1 欄（原來的欄仍保留 · 按 Ctrl+Z 復原）"
        }
        NoticeColumnsWord::SplitNeedsOne => "一次只能分割 1 欄（請選取一欄）",
        NoticeColumnsWord::JoinNeedsTwo => {
            "請選取相鄰的 2 欄以上進行合併（按一下欄的標題，再按住 Shift 按一下相鄰的欄）"
        }
        NoticeColumnsWord::UnreadableSplit => {
            "無法讀取分割方式（輸入分隔符號 · 規則運算式須是能分割的式子 · 固定寬度寫成 3,5 這樣）"
        }
        NoticeColumnsWord::NothingSplits => "依這種分割方式，任何一列的值都不會被分割（未新增欄）",
    }
}

/// 外からの変更と読み直しの知らせ。
const fn outside(word: NoticeOutsideWord) -> &'static str {
    match word {
        NoticeOutsideWord::Changed => "檔案已在外部變更 · 按 F5 重新載入",
        NoticeOutsideWord::ChangedEdited => {
            "檔案已在外部變更 · 已修改的值仍保留 · 若要捨棄並重新載入請按 F5"
        }
        NoticeOutsideWord::Missing => "找不到檔案（已被刪除或移動）· 放回原處後按 F5 重新載入",
        NoticeOutsideWord::MissingEdited => "找不到檔案（已被刪除或移動）· 已修改的值仍保留",
        NoticeOutsideWord::DiscardToReload => {
            "若要捨棄已修改的值並重新載入，請再按一次 F5（按其他鍵取消）"
        }
        NoticeOutsideWord::Reloaded => "已重新載入（讀取方式不變）",
        NoticeOutsideWord::ReloadFailed => "無法重新載入（無法開啟檔案）。表格保持原樣",
        NoticeOutsideWord::NothingToReload => "新表格沒有可重新載入的檔案",
    }
}

/// 書き出しの知らせ。
const fn export(word: NoticeExportWord) -> &'static str {
    match word {
        NoticeExportWord::Written => "已匯出（{0}） · 目前的檔案保持不變",
        NoticeExportWord::Busy => "正在匯出。完成之前無法修改",
        NoticeExportWord::Unrepresentable => {
            "有 {1} 個儲存格含有無法以 {0} 表示的字元，因此未匯出（已移到第一個這樣的儲存格）"
        }
        NoticeExportWord::SameFile => "匯出的目標與目前的檔案相同。請選擇其他名稱（未匯出）",
        NoticeExportWord::Cancelled => "已取消匯出。未建立目標檔案",
        NoticeExportWord::NoSpace => "匯出位置的可用空間不足，因此未匯出（需要 {0}，可用 {1}）",
        NoticeExportWord::Locked => "其他應用程式已開啟匯出的目標，因此無法匯出（請關閉後重試）",
        NoticeExportWord::ChangedOutside => "匯出期間檔案已在外部變更，因此已停止匯出",
        NoticeExportWord::Unplannable => "有無法讀取或過長的列，因此無法匯出",
        NoticeExportWord::Failed => "無法匯出",
    }
}

/// 選んだ範囲の集計の文。
const fn totals(word: NoticeTotalsWord) -> &'static str {
    match word {
        NoticeTotalsWord::Estimate => "估計",
        NoticeTotalsWord::DetailLimit => "超出統計上限",
        NoticeTotalsWord::Selection => "選取範圍",
        NoticeTotalsWord::ChooseCells => "請選取範圍或欄",
        NoticeTotalsWord::Counting => "正在計算加總 {0}%（按 Esc 停止）",
        NoticeTotalsWord::Stopped => "已停止計算加總",
        NoticeTotalsWord::Failed => "無法計算加總",
        NoticeTotalsWord::Truncated => "無法讀取長列的全部內容，因此無法計算加總",
        NoticeTotalsWord::RaggedHead => "欄數不同的列",
        NoticeTotalsWord::RaggedRows => "欄數不同的列：{0}",
        NoticeTotalsWord::Count => "個數 {0}",
        NoticeTotalsWord::AllRows => "{0}（所有列）",
        NoticeTotalsWord::VisibleRows => "{0}（可見列）",
        NoticeTotalsWord::Numbers => "數值 {0} 個",
        NoticeTotalsWord::NoNumbers => "無數值",
        NoticeTotalsWord::MixedCurrencies => "⚠ 日圓和美元混在一起",
        NoticeTotalsWord::Sum => "加總 {0}",
        NoticeTotalsWord::Overflow => "溢位",
        NoticeTotalsWord::Median => "中位數 {0}",
        NoticeTotalsWord::Quartile => "第{0}四分位數 {1}",
        NoticeTotalsWord::Histogram => "直方圖",
        NoticeTotalsWord::QuartileLimit => "精確四分位數與直方圖最多支援 {0} 個數值",
        NoticeTotalsWord::Average => "平均 {0}",
        NoticeTotalsWord::Range => "範圍 {0}～{1}",
        NoticeTotalsWord::Rewritten => "以其他格式讀取 {0}",
        NoticeTotalsWord::NotNumbers => "非數字 {0}",
        NoticeTotalsWord::Empties => "空白 {0}",
    }
}

/// 式のファイルの知らせ。
const fn sheet(word: NoticeSheetWord) -> &'static str {
    match word {
        NoticeSheetWord::NoFormulas => "沒有用公式建立的欄",
        NoticeSheetWord::Empty => "公式檔案中沒有公式",
        NoticeSheetWord::Form => "無法讀取公式檔案的第 {0} 行（請寫成「名稱 = 公式」）",
        NoticeSheetWord::Name => "公式檔案第 {0} 行：已有同名的欄",
        NoticeSheetWord::Formula => "無法讀取公式檔案第 {0} 行的公式：{1}",
        NoticeSheetWord::Cycle => "公式檔案第 {0} 行有循環參照",
        NoticeSheetWord::Read => "已從公式檔案新增 {0} 欄（Ctrl+Z 復原）",
        NoticeSheetWord::Written => "已匯出 {0} 個公式",
        NoticeSheetWord::Unwritable => "無法寫入公式檔案",
        NoticeSheetWord::TooLarge => "公式檔案過大，無法匯出",
        NoticeSheetWord::Unreadable => "無法讀取公式檔案（UTF-8 文字，最多 1 MB）",
        NoticeSheetWord::Source => "不能把公式匯出到已開啟的表格檔案",
    }
}
