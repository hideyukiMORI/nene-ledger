//! 文言の表: 繁體中文の表・詳細ペイン・セルの編集（ADR 0011 の決定 2）。まとまりごとに 1 関数。

use crate::table_detail_word::TableDetailWord;
use crate::table_find_word::TableFindWord;
use crate::table_hint_word::TableHintWord;
use crate::table_mark_word::TableMarkWord;
use crate::table_record_word::TableRecordWord;
use crate::table_replace_word::TableReplaceWord;
use crate::table_start_word::TableStartWord;
use crate::table_word::TableWord;

/// 語 `word` の繁體中文の型紙。
pub(crate) const fn text(word: TableWord) -> &'static str {
    match word {
        TableWord::RowNumber => "第 {0} 列",
        TableWord::ColumnNumber => "第 {0} 欄",
        TableWord::ListJoin => "{0}、{1}",
        TableWord::Hint(word) => hint(word),
        TableWord::Find(word) => find(word),
        TableWord::Replace(word) => replace(word),
        TableWord::Detail(word) => detail(word),
        TableWord::Mark(word) => mark(word),
        TableWord::Record(word) => record(word),
        TableWord::Start(word) => start(word),
    }
}

/// 状態の行の右側・窓の飾り・行へ飛ぶ段の案内。
const fn hint(word: TableHintWord) -> &'static str {
    match word {
        TableHintWord::PaletteHint => "F1 · Ctrl+Shift+P 開啟操作清單",
        TableHintWord::Entering => "輸入中 · Enter 確定 · Esc 取消 · F2 轉為編輯",
        TableHintWord::Editing => "編輯中 · Enter 確定 · Esc 取消 · F2 轉為輸入",
        TableHintWord::MenuLabel => "≡ 操作",
        TableHintWord::ReadOnly => "{0}（唯讀）",
        TableHintWord::MoveColumns => "放開後將欄移到此處（Esc 取消）",
        TableHintWord::MoveRows => "放開後將列移到此處（Esc 取消）",
        TableHintWord::DragSize => "{0} 列 × {1} 欄",
        TableHintWord::SaveThenClose => "儲存後關閉…",
        TableHintWord::StructureProblems => "結構問題 {0} 處（問題清單）",
        TableHintWord::StructureProblemsPartial => "結構問題 {0} 處 · 僅檢查了一部分（問題清單）",
        TableHintWord::Saving => "正在儲存…（Esc 取消）",
        TableHintWord::SavingPercent => "正在儲存… {0}%（Esc 取消）",
        TableHintWord::Exporting => "正在匯出…（Esc 取消）",
        TableHintWord::ExportingPercent => "正在匯出… {0}%（Esc 取消）",
        TableHintWord::CountingRows => "正在計算列數",
        TableHintWord::RowRange => "1～{0} 列",
        TableHintWord::GoToRange => "{0} · 1～{1} 欄",
        TableHintWord::RowsUpTo => "最多到第 {0} 列（Enter 跳到最後一列）",
        TableHintWord::ColumnsUpTo => "最多到第 {0} 欄（Enter 跳到最右邊的欄）",
    }
}

/// 検索（範囲の名札・結果の知らせ・絞り込む条件）。
const fn find(word: TableFindWord) -> &'static str {
    match word {
        TableFindWord::ScopeColumns => "範圍：{0}",
        TableFindWord::ScopeRow => "範圍：第 {0} 列 × {1}",
        TableFindWord::ScopeRows => "範圍：第 {0}～{1} 列 × {2}",
        TableFindWord::ColumnSpan => "{0}～{1}（{2} 欄）",
        TableFindWord::NotFound => "找不到",
        TableFindWord::Wrapped => "已從表格另一端繼續找到",
        TableFindWord::Stopped => "已停止尋找",
        TableFindWord::Failed => "無法讀取檔案，已停止尋找",
        TableFindWord::NothingToRepeat => "沒有可繼續尋找的內容",
        TableFindWord::BrokenPattern => "無法解析規則運算式",
        TableFindWord::HeaderProblem => "標題第 {0} 列有問題",
        TableFindWord::EditedStructure => "有未儲存的變更。儲存後將重新檢查",
        TableFindWord::NoRagged => "找不到符合的列",
        TableFindWord::NoShape => "標題的欄數不明",
        TableFindWord::NoUnclosedQuote => "沒有未閉合的引號",
        TableFindWord::OptionCase => "區分大小寫",
        TableFindWord::OptionWholeCell => "整個儲存格",
        TableFindWord::OptionRegex => "規則運算式",
        TableFindWord::OptionWidth => "區分全形半形",
        TableFindWord::OptionsOn => "{0}（已啟用：{1}）",
        TableFindWord::Finding => "正在尋找…（Esc 取消）",
        TableFindWord::FindingPercent => "正在尋找… {0}%（Esc 取消）",
    }
}

/// 全部の置換（欄の案内・状態の行・確かめの内訳）。
const fn replace(word: TableReplaceWord) -> &'static str {
    match word {
        TableReplaceWord::GuideReady => "將取代 {0} 個儲存格 · Enter 取代 · Esc 取消",
        TableReplaceWord::GuideCountingPercent => "正在計算要取代的儲存格… {0}% · Esc 取消",
        TableReplaceWord::GuideCounting => "正在計算要取代的儲存格… · Esc 取消",
        TableReplaceWord::GuideReplaced => "已取代 {0} 個儲存格 · 在表格中按 Ctrl+Z 復原",
        TableReplaceWord::NoMatchingCells => "沒有符合的儲存格",
        TableReplaceWord::TooMany => "超過 100 萬個儲存格，不進行取代（請縮小範圍或條件）",
        TableReplaceWord::Changed => "計算期間表格已變更（請再按 Alt+A）",
        TableReplaceWord::Stopped => "已取消取代",
        TableReplaceWord::Failed => "無法讀取檔案，已取消取代",
        TableReplaceWord::StatusReady => "將取代 {0} 個儲存格{1}（Enter 取代 · Esc 取消）",
        TableReplaceWord::StatusCountingPercent => "正在計算要取代的儲存格… {0}%（Esc 取消）",
        TableReplaceWord::StatusCounting => "正在計算要取代的儲存格…（Esc 取消）",
        TableReplaceWord::Variant => "也符合“{0}”等寫法不同的 {1} 個儲存格",
        TableReplaceWord::Erase => "取代內容為空，將刪除符合的部分",
        TableReplaceWord::Whole => "“{0}”→“{1}” {2} 個儲存格",
        TableReplaceWord::WholeOthers => "“{0}”→“{1}” {2} 個儲存格 · 另有 {3} 種",
        TableReplaceWord::Partial => "僅部分變更的 {0} 個儲存格：“{1}”→“{2}” 等",
    }
}

/// 詳細ペイン（案内・断り書き・見出しの行の補助の情報）。
const fn detail(word: TableDetailWord) -> &'static str {
    match word {
        TableDetailWord::CloseHint => "Ctrl+Shift+U 關閉",
        TableDetailWord::EditingHint => "編輯中 · Enter 確定 · Alt+Enter 換行 · Esc 取消",
        TableDetailWord::OriginalRow => "原始列",
        TableDetailWord::OutOfView => "〈游標所在列在可見範圍之外〉",
        TableDetailWord::Missing => "〈此列沒有此欄的儲存格〉",
        TableDetailWord::NoVisibleRows => "〈沒有可見的列〉",
        TableDetailWord::NoRows => "〈表格中沒有列（只有標題）〉",
        TableDetailWord::EmptyCell => "〈空白儲存格〉",
        TableDetailWord::MoreLines => "〈還有 {0} 行〉",
        TableDetailWord::RowTooWide => {
            "{0}（{1} 欄，標題為 {2} 欄 · 可用 Ctrl+Shift+P「超出標題」刪除）"
        }
        TableDetailWord::RowWidthDiffers => "{0}（欄數不同：{1} 欄，標題為 {2} 欄）",
        TableDetailWord::Characters => "{0} 個字元",
        TableDetailWord::BytesIn => "以 {0} 計 {1} 位元組",
        TableDetailWord::Unrepresentable => "含有 {0} 無法表示的字元「{1}」U+{2}",
        TableDetailWord::CheckWidth => "全形按 2 計，共 {0} 格",
        TableDetailWord::CompactCounts => "{0}字 {1}B {2}格",
        TableDetailWord::JsonPretty => "JSON（格式化顯示）",
    }
}

/// 表の印（見えない字）の名前。
const fn mark(word: TableMarkWord) -> &'static str {
    match word {
        TableMarkWord::LineBreak => "換行",
        TableMarkWord::Tab => "定位字元",
        TableMarkWord::IdeographicSpace => "全形空格",
        TableMarkWord::NoBreakSpace => "不換行空格",
        TableMarkWord::ZeroWidth => "零寬字元",
        TableMarkWord::Control => "控制字元",
    }
}

/// 元の行の編集（分け直しの見え・知らせ）と切り詰めた行。
const fn record(word: TableRecordWord) -> &'static str {
    match word {
        TableRecordWord::PreviewOne => "此列有 {0} 個儲存格",
        TableRecordWord::PreviewSplit => "分割為 {0} 列 · {1} 個儲存格",
        TableRecordWord::PreviewExpected => "{0}（標題 {1} 個儲存格）",
        TableRecordWord::CellRange => "{0}～{1}",
        TableRecordWord::ClosedOnSave => "儲存時在結尾閉合，下一列不變",
        TableRecordWord::KeptAsText => "引號當作文字儲存，下一列不變",
        TableRecordWord::ClosedOnSaveLast => "儲存時在結尾閉合",
        TableRecordWord::KeptAsTextLast => "引號當作文字儲存",
        TableRecordWord::PreviousRow => "上一列（第 {0} 列）",
        TableRecordWord::NextRow => "下一列（第 {0} 列）",
        TableRecordWord::FileLine => "{0}（檔案第 {1} 行）",
        TableRecordWord::FileLines => "{0}（檔案第 {1}～{2} 行）",
        TableRecordWord::CutWithTotal => "在 1 MiB 處截斷（整列 {0}）",
        TableRecordWord::CutUnknown => "在 1 MiB 處截斷（此列超過 1 MiB）",
        TableRecordWord::NoSource => "新增的列沒有原始文字。請儲存後再修改",
        TableRecordWord::NeedsSave => "此列或欄的順序有變更。請儲存後再修改原始列",
        TableRecordWord::Unread => "無法讀取原始列",
        TableRecordWord::TooLong => {
            "過長的列無法整體修改。如果引號未閉合，請選擇「當作文字讀取」重新開啟"
        }
        TableRecordWord::Malformed => "有無法讀取的位元組。請重新選擇編碼後再修改",
        TableRecordWord::Applied => "已重新讀取原始列（{0} 列） · Ctrl+Z 可復原",
    }
}

/// 引数なしの起動の入口。
const fn start(word: TableStartWord) -> &'static str {
    match word {
        TableStartWord::Heading => "要如何開始？",
        TableStartWord::NewTable => "建立新表格",
        TableStartWord::OpenFile => "開啟檔案…",
        TableStartWord::Keys => "Tab 選擇 · Enter 確定 · Esc 新表格",
        TableStartWord::ArgumentHint => "可透過引數指定檔案來開啟",
    }
}
