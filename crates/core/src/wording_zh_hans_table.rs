//! 文言の表: 简体中文の表・詳細ペイン・セルの編集（ADR 0011 の決定 2）。まとまりごとに 1 関数。

use crate::table_detail_word::TableDetailWord;
use crate::table_find_word::TableFindWord;
use crate::table_hint_word::TableHintWord;
use crate::table_mark_word::TableMarkWord;
use crate::table_record_word::TableRecordWord;
use crate::table_replace_word::TableReplaceWord;
use crate::table_start_word::TableStartWord;
use crate::table_word::TableWord;

/// 語 `word` の简体中文の型紙。
pub(crate) const fn text(word: TableWord) -> &'static str {
    match word {
        TableWord::RowNumber => "第 {0} 行",
        TableWord::ColumnNumber => "第 {0} 列",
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
        TableHintWord::PaletteHint => "F1 · Ctrl+Shift+P 打开操作列表",
        TableHintWord::Entering => "输入中 · Enter 确定 · Esc 取消 · F2 转为编辑",
        TableHintWord::Editing => "编辑中 · Enter 确定 · Esc 取消 · F2 转为输入",
        TableHintWord::MenuLabel => "≡ 操作",
        TableHintWord::ReadOnly => "{0}（只读）",
        TableHintWord::MoveColumns => "松开后将列移到此处（Esc 取消）",
        TableHintWord::MoveRows => "松开后将行移到此处（Esc 取消）",
        TableHintWord::DragSize => "{0} 行 × {1} 列",
        TableHintWord::SaveThenClose => "保存后关闭…",
        TableHintWord::StructureProblems => "结构问题 {0} 处（问题列表）",
        TableHintWord::StructureProblemsPartial => "结构问题 {0} 处 · 仅检查了一部分（问题列表）",
        TableHintWord::Saving => "正在保存…（Esc 取消）",
        TableHintWord::SavingPercent => "正在保存… {0}%（Esc 取消）",
        TableHintWord::Exporting => "正在导出…（Esc 取消）",
        TableHintWord::ExportingPercent => "正在导出… {0}%（Esc 取消）",
        TableHintWord::CountingRows => "正在统计行数",
        TableHintWord::RowRange => "1～{0} 行",
        TableHintWord::GoToRange => "{0} · 1～{1} 列",
        TableHintWord::RowsUpTo => "最多到第 {0} 行（Enter 转到最后一行）",
        TableHintWord::ColumnsUpTo => "最多到第 {0} 列（Enter 转到最右边的列）",
    }
}

/// 検索（範囲の名札・結果の知らせ・絞り込む条件）。
const fn find(word: TableFindWord) -> &'static str {
    match word {
        TableFindWord::ScopeColumns => "范围：{0}",
        TableFindWord::ScopeRow => "范围：第 {0} 行 × {1}",
        TableFindWord::ScopeRows => "范围：第 {0}～{1} 行 × {2}",
        TableFindWord::ColumnSpan => "{0}～{1}（{2} 列）",
        TableFindWord::NotFound => "未找到",
        TableFindWord::Wrapped => "已从表格另一端继续找到",
        TableFindWord::Stopped => "已停止查找",
        TableFindWord::Failed => "无法读取文件，已停止查找",
        TableFindWord::NothingToRepeat => "没有可继续查找的内容",
        TableFindWord::BrokenPattern => "正则表达式有误",
        TableFindWord::HeaderProblem => "表头第 {0} 行有问题",
        TableFindWord::EditedStructure => "有未保存的更改。保存后将重新检查",
        TableFindWord::NoRagged => "未找到符合条件的行",
        TableFindWord::NoShape => "表头的列数未知",
        TableFindWord::NoUnclosedQuote => "没有未闭合的引号",
        TableFindWord::OptionCase => "区分大小写",
        TableFindWord::OptionWholeCell => "整个单元格",
        TableFindWord::OptionRegex => "正则表达式",
        TableFindWord::OptionWidth => "区分全角半角",
        TableFindWord::OptionsOn => "{0}（已开启：{1}）",
        TableFindWord::Finding => "正在查找…（Esc 取消）",
        TableFindWord::FindingPercent => "正在查找… {0}%（Esc 取消）",
    }
}

/// 全部の置換（欄の案内・状態の行・確かめの内訳）。
const fn replace(word: TableReplaceWord) -> &'static str {
    match word {
        TableReplaceWord::GuideReady => "将替换 {0} 个单元格 · Enter 替换 · Esc 取消",
        TableReplaceWord::GuideCountingPercent => "正在统计要替换的单元格… {0}% · Esc 取消",
        TableReplaceWord::GuideCounting => "正在统计要替换的单元格… · Esc 取消",
        TableReplaceWord::GuideReplaced => "已替换 {0} 个单元格 · 在表格中按 Ctrl+Z 撤销",
        TableReplaceWord::NoMatchingCells => "没有匹配的单元格",
        TableReplaceWord::TooMany => "超过 100 万个单元格，不进行替换（请缩小范围或条件）",
        TableReplaceWord::Changed => "统计期间表格已更改（请再按 Alt+A）",
        TableReplaceWord::Stopped => "已取消替换",
        TableReplaceWord::Failed => "无法读取文件，已取消替换",
        TableReplaceWord::StatusReady => "将替换 {0} 个单元格{1}（Enter 替换 · Esc 取消）",
        TableReplaceWord::StatusCountingPercent => "正在统计要替换的单元格… {0}%（Esc 取消）",
        TableReplaceWord::StatusCounting => "正在统计要替换的单元格…（Esc 取消）",
        TableReplaceWord::Variant => "还匹配“{0}”等写法不同的 {1} 个单元格",
        TableReplaceWord::Erase => "替换内容为空，将删除匹配的部分",
        TableReplaceWord::Whole => "“{0}”→“{1}” {2} 个单元格",
        TableReplaceWord::WholeOthers => "“{0}”→“{1}” {2} 个单元格 · 另有 {3} 种",
        TableReplaceWord::Partial => "仅部分更改的 {0} 个单元格：“{1}”→“{2}” 等",
    }
}

/// 詳細ペイン（案内・断り書き・見出しの行の補助の情報）。
const fn detail(word: TableDetailWord) -> &'static str {
    match word {
        TableDetailWord::CloseHint => "Ctrl+Shift+U 关闭",
        TableDetailWord::EditingHint => "编辑中 · Enter 确定 · Alt+Enter 换行 · Esc 取消",
        TableDetailWord::OriginalRow => "原始行",
        TableDetailWord::OutOfView => "〈光标所在行在可见范围之外〉",
        TableDetailWord::Missing => "〈此行没有此列的单元格〉",
        TableDetailWord::NoVisibleRows => "〈没有可见的行〉",
        TableDetailWord::NoRows => "〈表格中没有行（只有表头）〉",
        TableDetailWord::EmptyCell => "〈空单元格〉",
        TableDetailWord::MoreLines => "〈还有 {0} 行〉",
        TableDetailWord::RowTooWide => {
            "{0}（{1} 列，表头为 {2} 列 · 可按 Ctrl+Shift+P 搜“超出表头”删除）"
        }
        TableDetailWord::RowWidthDiffers => "{0}（列数不同：{1} 列，表头为 {2} 列）",
        TableDetailWord::Characters => "{0} 个字符",
        TableDetailWord::BytesIn => "按 {0} 计 {1} 字节",
        TableDetailWord::Unrepresentable => "含有 {0} 无法表示的字符“{1}”U+{2}",
        TableDetailWord::CheckWidth => "全角按 2 计，共 {0} 格",
        TableDetailWord::CompactCounts => "{0}字 {1}B {2}格",
        TableDetailWord::JsonPretty => "JSON（格式化显示）",
    }
}

/// 表の印（見えない字）の名前。
const fn mark(word: TableMarkWord) -> &'static str {
    match word {
        TableMarkWord::LineBreak => "换行符",
        TableMarkWord::Tab => "制表符",
        TableMarkWord::IdeographicSpace => "全角空格",
        TableMarkWord::NoBreakSpace => "不换行空格",
        TableMarkWord::ZeroWidth => "零宽字符",
        TableMarkWord::Control => "控制字符",
    }
}

/// 元の行の編集（分け直しの見え・知らせ）と切り詰めた行。
const fn record(word: TableRecordWord) -> &'static str {
    match word {
        TableRecordWord::PreviewOne => "此行有 {0} 个单元格",
        TableRecordWord::PreviewSplit => "拆分为 {0} 行 · {1} 个单元格",
        TableRecordWord::PreviewExpected => "{0}（表头 {1} 个单元格）",
        TableRecordWord::CellRange => "{0}～{1}",
        TableRecordWord::ClosedOnSave => "保存时在末尾闭合，下一行不变",
        TableRecordWord::KeptAsText => "引号按字符保存，下一行不变",
        TableRecordWord::ClosedOnSaveLast => "保存时在末尾闭合",
        TableRecordWord::KeptAsTextLast => "引号按字符保存",
        TableRecordWord::PreviousRow => "上一行（第 {0} 行）",
        TableRecordWord::NextRow => "下一行（第 {0} 行）",
        TableRecordWord::FileLine => "{0}（文件第 {1} 行）",
        TableRecordWord::FileLines => "{0}（文件第 {1}～{2} 行）",
        TableRecordWord::CutWithTotal => "在 1 MiB 处截断（整行 {0}）",
        TableRecordWord::CutUnknown => "在 1 MiB 处截断（此行超过 1 MiB）",
        TableRecordWord::NoSource => "新增的行没有原始文本。请保存后再修改",
        TableRecordWord::NeedsSave => "此行或列的顺序有更改。请保存后再修改原始行",
        TableRecordWord::Unread => "无法读取原始行",
        TableRecordWord::TooLong => {
            "过长的行无法整体修改。如果引号未闭合，请用“按普通字符读取”重新打开"
        }
        TableRecordWord::Malformed => "存在无法读取的字节。请重新选择字符编码后再修改",
        TableRecordWord::Applied => "已重新读取原始行（{0} 行）· 按 Ctrl+Z 撤销",
    }
}

/// 引数なしの起動の入口。
const fn start(word: TableStartWord) -> &'static str {
    match word {
        TableStartWord::Heading => "如何开始？",
        TableStartWord::NewTable => "新建表格",
        TableStartWord::OpenFile => "打开文件…",
        TableStartWord::Keys => "Tab 选择 · Enter 确定 · Esc 新建表格",
        TableStartWord::ArgumentHint => "也可在启动时用参数指定要打开的文件",
    }
}
