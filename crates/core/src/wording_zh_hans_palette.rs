//! 文言の表: 简体中文のパレット（見出し・欄の案内・段の文）（ADR 0011 の決定 2）。

use crate::column_menu_word::ColumnMenuWord;
use crate::formula_blank::FormulaBlank;
use crate::formula_fault::FormulaFault;
use crate::palette_about_word::PaletteAboutWord;
use crate::palette_aspect_word::PaletteAspectWord;
use crate::palette_columns_word::PaletteColumnsWord;
use crate::palette_compare_word::PaletteCompareWord;
use crate::palette_encoding_word::PaletteEncodingWord;
use crate::palette_export_word::PaletteExportWord;
use crate::palette_field_word::PaletteFieldWord;
use crate::palette_find_word::PaletteFindWord;
use crate::palette_formula_word::PaletteFormulaWord;
use crate::palette_group_word::PaletteGroupWord;
use crate::palette_heading_word::PaletteHeadingWord;
use crate::palette_hint_word::PaletteHintWord;
use crate::palette_key_word::PaletteKeyWord;
use crate::palette_procedure_fault_word::PaletteProcedureFaultWord;
use crate::palette_procedure_word::PaletteProcedureWord;
use crate::palette_reading_word::PaletteReadingWord;
use crate::palette_repair_word::PaletteRepairWord;
use crate::palette_row_word::PaletteRowWord;
use crate::palette_run_item_word::PaletteRunItemWord;
use crate::palette_split_word::PaletteSplitWord;
use crate::palette_structure_word::PaletteStructureWord;
use crate::palette_sum_word::PaletteSumWord;
use crate::palette_word::PaletteWord;
use crate::validation_word::ValidationWord;
use crate::vim_help_word::VimHelpWord;

/// 語 `word` の简体中文の型紙。
pub(crate) const fn text(word: PaletteWord) -> &'static str {
    match word {
        PaletteWord::ColumnMenu(word) => column_menu(word),
        PaletteWord::Validation(word) => validation(word),
        PaletteWord::Theme => "配色",
        PaletteWord::Heading(word) => heading(word),
        PaletteWord::Field(word) => field(word),
        PaletteWord::Columns(word) => columns(word),
        PaletteWord::Formula(word) => formula(word),
        PaletteWord::Fault(word) => fault(word),
        PaletteWord::Blank(word) => blank(word),
        PaletteWord::Find(word) => find(word),
        PaletteWord::Hint(word) => hint(word),
        PaletteWord::Vim(word) => vim_help(word),
        PaletteWord::Row(word) => row(word),
        PaletteWord::Reading(word) => reading(word),
        PaletteWord::Aspect(word) => aspect(word),
        PaletteWord::Export(word) => export(word),
        PaletteWord::Key(word) => key(word),
        PaletteWord::About(word) => about(word),
        PaletteWord::Encoding(word) => encoding(word),
        PaletteWord::Repair(word) => repair(word),
        PaletteWord::Structure(word) => structure(word),
        PaletteWord::Split(word) => split(word),
        PaletteWord::Sum(word) => sum(word),
        PaletteWord::Compare(word) => compare(word),
        PaletteWord::RunItem(word) => run_item(word),
        PaletteWord::Procedure(word) => procedure(word),
        PaletteWord::ProcedureFault(word) => procedure_fault(word),
        PaletteWord::Group(word) => group(word),
    }
}

/// 何も打っていない操作の一覧の見出し。
const fn heading(word: PaletteHeadingWord) -> &'static str {
    match word {
        PaletteHeadingWord::Recent => "最近使用的操作",
        PaletteHeadingWord::Frequent => "常用",
        PaletteHeadingWord::File => "文件",
        PaletteHeadingWord::Find => "查找和替换",
        PaletteHeadingWord::Edit => "编辑",
        PaletteHeadingWord::RowsColumns => "行和列",
        PaletteHeadingWord::MoveSelect => "移动和选择",
        PaletteHeadingWord::Reading => "读取方式和字符编码（出现乱码时）",
        PaletteHeadingWord::View => "视图",
        PaletteHeadingWord::Help => "帮助",
        PaletteHeadingWord::Categories => "按分类选择",
    }
}

/// 欄が空のときの案内。
const fn field(word: PaletteFieldWord) -> &'static str {
    match word {
        PaletteFieldWord::Commands => "输入想做的事来查找（例：保存、替换、编码）",
        PaletteFieldWord::GoTo => "行号（例：1200；同时指定列则 1200,3）",
        PaletteFieldWord::Find => "查找内容（Enter 下一个 · Shift+Enter 上一个）",
        PaletteFieldWord::SavePath => "要保存到的文件路径（例：/srv/data/表.csv）",
        PaletteFieldWord::ExportPath => "要导出到的文件路径（例：/srv/data/表-导出.csv）",
        PaletteFieldWord::RoundtripSave => "要继续保存吗？（↑ ↓ 选择，Enter 确定）",
        PaletteFieldWord::RoundtripExport => "要继续导出吗？（↑ ↓ 选择，Enter 确定）",
        PaletteFieldWord::Export => "选择导出格式（↑ ↓ 选项目 · ← → 改值）",
        PaletteFieldWord::Keys => "输入按键或操作名称来筛选（例：ctrl、shift、复制）",
        PaletteFieldWord::About => "关于此应用（Esc 关闭）",
        PaletteFieldWord::Problems => "问题列表（Enter 转到第一行）",
        PaletteFieldWord::EncodingIssues => "字符编码问题（Enter 跳转，Esc 中止）",
        PaletteFieldWord::Themes => "用英文字母输入配色名称（例：solarized）",
        PaletteFieldWord::Candidates => "用英文字母筛选（例：tab, comma）。按检测得分从高到低",
    }
}

/// 式で列を作る段の文。
const fn formula(word: PaletteFormulaWord) -> &'static str {
    match word {
        PaletteFormulaWord::Argument => "{0} · 第 {1} 个参数 · {2}",
        PaletteFormulaWord::Condition => "条件",
        PaletteFormulaWord::WhenTrue => "为真时的值",
        PaletteFormulaWord::WhenFalse => "为假时的值",
        PaletteFormulaWord::Number => "数值",
        PaletteFormulaWord::Digits => "舍入位数",
        PaletteFormulaWord::Value => "值",
        PaletteFormulaWord::Fallback => "为空时的值（可选）",
        PaletteFormulaWord::TextValue => "文本",
        PaletteFormulaWord::Characters => "字符数（可选）",
        PaletteFormulaWord::WithTax => "含税 · {0}",
        PaletteFormulaWord::Multiply => "乘以比率 · {0}",
        PaletteFormulaWord::JoinColumns => "拼接两列 · {0}",
        PaletteFormulaWord::Complete => "按 Tab 插入 · {0}",
        PaletteFormulaWord::RewriteHint => "Enter 重写此列 · Tab：改为在右侧新建列",
        PaletteFormulaWord::BesideHint => "Enter 在右侧新建列 · Tab：改为重写此列",
        PaletteFormulaWord::Field => "公式（例如 含税 = ROUNDDOWN([单价]*110%, 0)）",
        PaletteFormulaWord::Hint => "Enter 在右侧添加一列 · 空单元格不当作 0（可用 NZ([列])）",
        PaletteFormulaWord::Empty => "输入后预览可见行 · ↑ 历史公式 · [列]? 模板",
        PaletteFormulaWord::Name => "计算{0}",
        PaletteFormulaWord::At => "第 {0} 个字符：{1}",
        PaletteFormulaWord::Blank => "（结果为空：{0}）",
    }
}

/// 式が読めなかった理由。
const fn fault(word: FormulaFault) -> &'static str {
    match word {
        FormulaFault::Empty => "请输入公式",
        FormulaFault::TooLong => "公式太长（最多 1,000 个字符）",
        FormulaFault::TooDeep => "括号或函数嵌套过深（最多 32 层）",
        FormulaFault::Unexpected => "此处不能有该字符，或公式不完整",
        FormulaFault::UnclosedText => "文本缺少结尾的 \"",
        FormulaFault::UnclosedColumn => "列缺少结尾的 ]",
        FormulaFault::UnknownColumn => "没有该名称的列（也可以写 [#3] 按序号指定）",
        FormulaFault::AmbiguousColumn => "有多个同名的列（请写 [#3] 按序号指定）",
        FormulaFault::UnknownFunction => {
            "未知的函数（IF, AND, OR, NOT, ROUND, ROUNDDOWN, ROUNDUP, NZ, LEFT）"
        }
        FormulaFault::Arguments => "函数的参数个数不对",
        FormulaFault::BadNumber => "不是有效的数字",
        FormulaFault::Percent => "% 只能跟在数字后面，例如 110%",
        FormulaFault::Power => "不支持 ^（乘方）",
        FormulaFault::Chain => "比较不能连写（请使用 AND）",
        FormulaFault::Truth => "条件（TRUE/FALSE）不能当作数字或文本；条件的位置请写比较",
        FormulaFault::Compare => "无法比较（文本与数字，或文本之间比大小）",
    }
}

/// 式の結果が空になる理由の呼び名。
const fn blank(word: FormulaBlank) -> &'static str {
    match word {
        FormulaBlank::Empty => "空单元格",
        FormulaBlank::Unreadable => "无法读作数字的值",
        FormulaBlank::DivideByZero => "除以零",
        FormulaBlank::Overflow => "位数溢出",
        FormulaBlank::Argument => "参数不符",
    }
}

/// 列の分割と結合の段の文。
const fn columns(word: PaletteColumnsWord) -> &'static str {
    match word {
        PaletteColumnsWord::SplitLiteral => "用于拆分的分隔符（例：- 或空格）",
        PaletteColumnsWord::SplitPattern => "拆分位置的正则表达式（例：[-/年月]）",
        PaletteColumnsWord::SplitWidths => "用逗号列出字符数（例：3,5,2）",
        PaletteColumnsWord::Join => "用于连接的分隔符（可留空）",
        PaletteColumnsWord::SplitHint => "Enter 在右侧添加列（保留原列）· Tab 切换拆分方式：{0}",
        PaletteColumnsWord::JoinHint => "Enter 将所选列合并为一列添加到右侧（保留原列）",
        PaletteColumnsWord::SplitEmpty => "输入后，这里会显示可见行的拆分结果",
        PaletteColumnsWord::JoinEmpty => "不输入分隔符则直接合并",
    }
}

/// 探す段と置換の段の文。
const fn find(word: PaletteFindWord) -> &'static str {
    match word {
        PaletteFindWord::MatchCase => "区分大小写",
        PaletteFindWord::WholeCell => "整个单元格",
        PaletteFindWord::Regex => "正则",
        PaletteFindWord::MatchWidth => "区分全角半角",
        PaletteFindWord::MatchKana => "区分平/片假名",
        PaletteFindWord::FindLabel => "查找",
        PaletteFindWord::ReplaceLabel => "替换为",
        PaletteFindWord::FindText => "要查找的内容",
        PaletteFindWord::ReplaceText => "替换成的内容（留空则删除匹配处）",
        PaletteFindWord::BrokenRegex => "正则表达式有误",
        PaletteFindWord::ReplaceScoped => "{0} · Enter 替换并到下一个 · Alt+A 全部",
        PaletteFindWord::ReplaceKeys => "Enter 替换并到下一个 · Alt+A 全部 · Tab 切换输入栏",
    }
}

/// 欄の下の案内と、候補の所に出す 1 行。
const fn hint(word: PaletteHintWord) -> &'static str {
    match word {
        PaletteHintWord::Print => "打印",
        PaletteHintWord::TryTheme => "Enter 确定 · Esc 还原 · 预览：{0}",
        PaletteHintWord::TryReopen => "Enter 重新打开 · Esc 还原 · 预览：{0}",
        PaletteHintWord::ExportTurn => "Enter 或 ← → 更改值 · 不会改动当前文件",
        PaletteHintWord::ExportChoose => "Enter 选择导出位置 · 不会改动当前文件",
        PaletteHintWord::RoundtripCells => "回读时字符可能改变：{0} 个单元格（日元符号、上划线等）",
        PaletteHintWord::GoToHelp => "请用数字输入行号（同时指定列则 1200,3）",
        PaletteHintWord::GoToRow => "Enter 转到第 {0} 行",
        PaletteHintWord::GoToCell => "Enter 转到第 {0} 行 · 第 {1} 列",
        PaletteHintWord::Overwrite => "此文件已存在。再按一次 Enter 覆盖，Esc 取消",
        PaletteHintWord::SaveHere => "Enter 以此路径另存（格式和字符编码保持不变）",
        PaletteHintWord::ExportHere => "Enter 导出（{0}）",
        PaletteHintWord::NoMatch => "没有与“{0}”匹配的{1}",
        PaletteHintWord::Planned => "“{0}”功能尚未提供（计划在以后的版本中加入）",
    }
}

/// 候補の行の名前・右の字・候補の呼び名。
const fn row(word: PaletteRowWord) -> &'static str {
    match word {
        PaletteRowWord::Command => "操作",
        PaletteRowWord::Key => "按键",
        PaletteRowWord::Line => "行",
        PaletteRowWord::Kind => "类型",
        PaletteRowWord::Problem => "问题",
        PaletteRowWord::Language => "语言",
        PaletteRowWord::Candidate => "候选项",
        PaletteRowWord::Light => "浅色",
        PaletteRowWord::Dark => "深色",
        PaletteRowWord::CurrentTheme => "当前配色 · {0}",
        PaletteRowWord::Count => "{0} 处",
        PaletteRowWord::InspectEncoding => "取消并打开问题列表",
        PaletteRowWord::EnterToGo => "Enter 跳转",
        PaletteRowWord::Score => "{0}% · {1} 列",
        PaletteRowWord::RoundtripSave => "已了解字符可能改变，继续保存",
        PaletteRowWord::RoundtripSaveStop => "取消保存",
        PaletteRowWord::RoundtripExport => "已了解字符可能改变，继续导出",
        PaletteRowWord::RoundtripExportStop => "取消导出",
        PaletteRowWord::Back => "返回",
    }
}

/// 読み方の候補の名前。
const fn reading(word: PaletteReadingWord) -> &'static str {
    match word {
        PaletteReadingWord::UnclosedToEnd => "将直到末尾的内容作为一个单元格（默认，RFC 4180）",
        PaletteReadingWord::UnclosedLiteral => "将未闭合的引号按普通字符读取（其后正常拆分）",
        PaletteReadingWord::NoHeader => "无表头",
        PaletteReadingWord::HeaderOne => "第 {0} 行为表头",
        PaletteReadingWord::HeaderRange => "第 {0}～{1} 行为表头",
        PaletteReadingWord::QuoteRfc => "引号内用 \"\" 表示引号（RFC 4180）",
        PaletteReadingWord::QuoteSingle => "用单引号（'）括起",
        PaletteReadingWord::QuoteOther => "用 {0} 括起，用 {0}{0} 表示 {0}",
        PaletteReadingWord::QuoteBackslash => "引号内用 \\ 转义",
        PaletteReadingWord::QuoteOtherBackslash => "用 {0} 括起，内部用 \\ 转义",
        PaletteReadingWord::NoQuoteBackslash => "无引号，用 \\ 转义",
        PaletteReadingWord::Plain => "不使用引号和转义",
        PaletteReadingWord::Dialect => "{0}、{1}",
        PaletteReadingWord::Current => "当前读取方式",
    }
}

/// 読み方の面ごとの欄の案内・呼び名と、文字コードの注。
const fn aspect(word: PaletteAspectWord) -> &'static str {
    match word {
        PaletteAspectWord::NoteJis => "JIS X 0201/0208（无扩展）",
        PaletteAspectWord::FilterDelimiter => "用英文字母筛选，或输入一个分隔符（例：tab, #）",
        PaletteAspectWord::FilterEncoding => "用英文字母筛选（例：sjis, utf8）",
        PaletteAspectWord::FilterQuoting => "用英文字母筛选（例：single）",
        PaletteAspectWord::FilterHeader => "按行号筛选（例：2、2-3）",
        PaletteAspectWord::FilterUnclosed => "用英文字母筛选（例：literal）",
        PaletteAspectWord::Encoding => "字符编码",
        PaletteAspectWord::Delimiter => "分隔符",
        PaletteAspectWord::Quoting => "引号处理方式",
        PaletteAspectWord::HeaderRow => "表头行",
        PaletteAspectWord::UnclosedQuote => "未闭合引号的读取方式",
        PaletteAspectWord::NoteUtf8 => "多数工具的标准",
        PaletteAspectWord::NoteUtf8Bom => "Excel 可打开的 UTF-8",
        PaletteAspectWord::NoteShiftJis => "Windows 和 Excel 的日文编码",
        PaletteAspectWord::NoteEucJp => "旧式 Unix 的日文编码",
        PaletteAspectWord::NoteWindows1252 => "Windows 的西欧语言编码",
        PaletteAspectWord::NoteUtf16 => "Excel 的 Unicode 文本",
    }
}

/// 書き出しの段の文。
const fn export(word: PaletteExportWord) -> &'static str {
    match word {
        PaletteExportWord::Template => "按此顺序在左侧选中列并打开导出设置",
        PaletteExportWord::TemplateRepeated => "第 {0} 项名称重复",
        PaletteExportWord::TemplateAmbiguous => "第 {0} 项匹配多列",
        PaletteExportWord::TemplateMissing => "找不到第 {0} 项对应的列",
        PaletteExportWord::SaveCount => "输出 {0} 行   新增 {1}   删除 {2}",
        PaletteExportWord::SaveOrder => "原始行顺序已更改",
        PaletteExportWord::SaveSchema => "列结构已更改",
        PaletteExportWord::SaveCells => "更改 {0} 行（隐藏 {1} 行）  {2} 个单元格",
        PaletteExportWord::SaveExamples => "原始行、列  {0}",
        PaletteExportWord::SaveBreaks => "原始换行符 {0}   新增行 {1}",
        PaletteExportWord::MatchScope => "所有行，含未保存的编辑   左 / 右",
        PaletteExportWord::MatchEqual => "相同",
        PaletteExportWord::MatchChanged => "更改",
        PaletteExportWord::MatchLeft => "仅左侧",
        PaletteExportWord::MatchRight => "仅右侧",
        PaletteExportWord::MatchDuplicate => "重复 · 检查候选行",
        PaletteExportWord::MatchMissing => "缺少键",
        PaletteExportWord::MatchLimit => "超出比较上限",
        PaletteExportWord::MatchHelp => "请打开另一个表并按文件顺序指定列号",
        PaletteExportWord::MatchTotal => "输入行数",
        PaletteExportWord::MatchKeys => "↓ 异常   Ctrl+Shift+S CSV",
        PaletteExportWord::MatchJump => "↑↓ 异常   ← 左行   → 右行   Tab 列",
        PaletteExportWord::MatchSave => "新建异常 CSV   Enter / Esc",
        PaletteExportWord::MatchSaved => "已导出",
        PaletteExportWord::MatchFailed => "无法导出。未更改已有文件",
        PaletteExportWord::MatchAdded => "新增行",
        PaletteExportWord::MatchAbsent => "无单元格",
        PaletteExportWord::TemplateWait => "请检查表头、可见行及索引进度",
        PaletteExportWord::Tab => "制表符",
        PaletteExportWord::Semicolon => "分号",
        PaletteExportWord::Pipe => "竖线",
        PaletteExportWord::Comma => "逗号",
        PaletteExportWord::AsNeeded => "仅在需要时",
        PaletteExportWord::AllCells => "所有单元格",
        PaletteExportWord::Describe => "{0} · {1} · {2} · 引号 {3}",
        PaletteExportWord::Encoding => "字符编码",
        PaletteExportWord::Delimiter => "分隔符",
        PaletteExportWord::LineBreak => "换行符",
        PaletteExportWord::Quotes => "引号",
        PaletteExportWord::Rows => "行",
        PaletteExportWord::AllRows => "全部 · 保存顺序",
        PaletteExportWord::Selection => "选区",
        PaletteExportWord::SelectedColumns => "所选列含表头",
        PaletteExportWord::VisibleRows => "可见行 · 显示顺序",
        PaletteExportWord::Write => "以此格式导出…",
    }
}

/// キーの一覧に出す、パレットに無い操作の名前。
const fn key(word: PaletteKeyWord) -> &'static str {
    match word {
        PaletteKeyWord::MoveCursor => "移动光标",
        PaletteKeyWord::ExtendSelection => "扩展选区",
        PaletteKeyWord::Page => "移动一屏",
        PaletteKeyWord::RowEnds => "移到行首或行尾",
        PaletteKeyWord::ExtendClick => "将选区扩展到单击的单元格",
        PaletteKeyWord::AddRange => "添加不相邻的区域",
        PaletteKeyWord::Sideways => "横向滚动",
        PaletteKeyWord::WheelZoom => "更改文字大小",
        PaletteKeyWord::NextTheme => "预览下一个配色",
        PaletteKeyWord::PreviousTheme => "预览上一个配色",
        PaletteKeyWord::Palette => "打开命令面板",
        PaletteKeyWord::Cancel => "取消 / 还原",
        PaletteKeyWord::EditCell => "从末尾继续编辑单元格（切换输入与编辑）",
        PaletteKeyWord::SwitchTyping => "在单元格与详情窗格之间切换输入位置",
        PaletteKeyWord::ClearCell => "清空单元格",
        PaletteKeyWord::BreakLine => "在单元格内换行",
        PaletteKeyWord::FillSelection => "填入所选区域的所有单元格",
        PaletteKeyWord::Advance => "确认并向右、左、上移动",
    }
}

/// 「このアプリについて」の行。
const fn about(word: PaletteAboutWord) -> &'static str {
    match word {
        PaletteAboutWord::License => "可自由使用；修改须保留署名",
        PaletteAboutWord::Distribution => "分发须免费；禁止销售",
        PaletteAboutWord::Warranty => {
            "无担保（NeNe Ledger License 1.0 · LicenseRef-NeNe-Ledger-1.0）"
        }
        PaletteAboutWord::Notices => "全文见 LICENSE，组件的版权声明见 THIRD-PARTY-NOTICES.txt",
    }
}

/// 文字コードの問題の一覧の文。
const fn encoding(word: PaletteEncodingWord) -> &'static str {
    match word {
        PaletteEncodingWord::ScopeSave => "要保存的已编辑单元格",
        PaletteEncodingWord::ScopeExport => "要导出的整个表格",
        PaletteEncodingWord::Counting => "检查中 · 已检查 {0} 个单元格 · Esc 中止",
        PaletteEncodingWord::NoIssues => "未发现字符编码问题",
        PaletteEncodingWord::PageSummary => "{0}–{1} / {2} 个单元格 · 无法写入 {3} · 字符会变 {4}",
        PaletteEncodingWord::IssueUnrepresentable => "第 {0} 行 · 第 {1} 列 · 无法写入“{2}”U+{3}",
        PaletteEncodingWord::IssueRoundtrip => "第 {0} 行 · 第 {1} 列 · 字符会变“{2}”U+{3}",
        PaletteEncodingWord::FirstPage => "最前 100 项",
        PaletteEncodingWord::PreviousPage => "上 100 项",
        PaletteEncodingWord::NextPage => "下 100 项",
        PaletteEncodingWord::LastPage => "最后 100 项",
        PaletteEncodingWord::ContinueSave => "要继续以 {0} 保存吗？（↑ ↓ · Enter 确定）",
        PaletteEncodingWord::ContinueExport => "要继续以 {0} 导出吗？（↑ ↓ · Enter 确定）",
        PaletteEncodingWord::HiddenRow => "第 {1} 行、第 {2} 列已隐藏 · {0}",
        PaletteEncodingWord::InHeader => "{0} · 表头 第 {1} 行、第 {2} 列",
        PaletteEncodingWord::InTable => "{0} · 表格 第 {1} 行、第 {2} 列",
    }
}

/// 文字コードの問題の字の、置き換えの候補の案内。
const fn repair(word: PaletteRepairWord) -> &'static str {
    match word {
        PaletteRepairWord::Readback => "替换候选“{0}”U+{1} · 回读",
        PaletteRepairWord::Mapping => "替换候选“{0}”U+{1} · 映射差异",
        PaletteRepairWord::NoCandidate => "无替换候选",
        PaletteRepairWord::DifferentCharacter => "这是另一个字符。请确认含义是否相同",
        PaletteRepairWord::KeepWithUtf8 => "要保留原字符，请以其他格式导出为 UTF-8",
        PaletteRepairWord::ReceiverDiffers => "请注意，字符可能因接收方而不同",
        PaletteRepairWord::FirstOnly => "仅显示第一个问题字符。修正后保存前请再次检查",
        PaletteRepairWord::CopyCandidate => "Ctrl+C 复制候选 · 编辑、查找替换请先按 Esc",
        PaletteRepairWord::MoveOnly => "Enter 仅跳转。编辑、查找替换请先按 Esc",
    }
}

/// 構造の問題の一覧の文。
const fn structure(word: PaletteStructureWord) -> &'static str {
    match word {
        PaletteStructureWord::Columns => "列数与表头不同",
        PaletteStructureWord::UnclosedQuote => "引号未闭合",
        PaletteStructureWord::InvalidEncoding => "无法按字符编码读取的字节",
        PaletteStructureWord::TrailingQuote => "闭合的引号后面还有字符",
        PaletteStructureWord::Unasked => "索引建立完成后将检查结构",
        PaletteStructureWord::Counting => "正在检查结构…",
        PaletteStructureWord::Stale => "文件已在外部更改。请按 F5 重新读取",
        PaletteStructureWord::Failed => "无法检查结构。请重新读取后再试",
        PaletteStructureWord::Edited => "有未保存的更改。保存后将重新检查结构",
        PaletteStructureWord::PartialUnknown => "仅检查了一部分 · 表头列数未知，未比较",
        PaletteStructureWord::PartialUnknownSkipped => {
            "仅检查了一部分 · 表头列数未知，未比较 · 未读 {0} 行"
        }
        PaletteStructureWord::PartialLong => "仅检查了一部分 · 有 {0} 个长行未能完整读取",
        PaletteStructureWord::NoProblems => "未发现结构问题",
        PaletteStructureWord::Keys => "Enter 跳到第一行 · F8 / Shift+F8 跳到同类的下一个 / 上一个",
    }
}

const fn vim_help(word: VimHelpWord) -> &'static str {
    match word {
        VimHelpWord::Search => "Vim  搜索按键或操作",
        VimHelpWord::Practice => "初识 Vim · 用示例表练习",
        VimHelpWord::Toggle => "切换普通与 Vim",
        VimHelpWord::Move => "向左、下、上、右移动",
        VimHelpWord::Down => "向下两行，先输入次数",
        VimHelpWord::Top => "回到第一行",
        VimHelpWord::Bottom => "末行 / 指定行",
        VimHelpWord::Cell => "显示顺序第 5 行第 5 列",
        VimHelpWord::Original => "原表第 5 行第 5 列（含表头）",
        VimHelpWord::Address => "跳到指定行或行范围末尾",
        VimHelpWord::Relative => "下两行 / 上一行 / 末行",
        VimHelpWord::Ends => "首列 / 末列",
        VimHelpWord::Nonblank => "首个 / 最后一个非空单元格",
        VimHelpWord::Next => "下一个 / 上一个非空单元格",
        VimHelpWord::Lines => "下行 / 上行首个值",
        VimHelpWord::Screen => "屏幕顶部、中部、底部",
        VimHelpWord::Scroll => "当前行置顶、居中、置底",
        VimHelpWord::Page => "向下 / 上半屏",
        VimHelpWord::Find => "向前 / 向后搜索",
        VimHelpWord::Again => "下一个 / 反向 / 第三个",
        VimHelpWord::Exact => "精确搜索当前值",
        VimHelpWord::Partial => "搜索包含当前值的单元格",
        VimHelpWord::Edit => "从开头 / 末尾编辑",
        VimHelpWord::Escape => "确认编辑并回到普通模式",
        VimHelpWord::Replace => "打开替换",
        VimHelpWord::One => "当前单元格首个 A 换为 B",
        VimHelpWord::All => "全表 A 换为 B，确认数量",
        VimHelpWord::Undo => "撤销 / 重做",
        VimHelpWord::Mark => "标记 / 返回单元格",
        VimHelpWord::Jump => "上一个 / 下一个跳转",
        VimHelpWord::Scan => "向右找 X / 停在 X 前",
        VimHelpWord::Blank => "上一 / 下一空行",
        VimHelpWord::Labels => "按行列标签跳转",
        VimHelpWord::Task => "在此输入半角英文字符",
        VimHelpWord::Type => "按键",
        VimHelpWord::Retry => "按 Backspace 改正，或点此清空",
        VimHelpWord::Osaka => "查找 Osaka",
        VimHelpWord::Nara => "把 Osaka 改为 Nara，下一步会撤销",
        VimHelpWord::Restore => "撤销并恢复 Osaka",
        VimHelpWord::Done => "完成！原表未更改",
        VimHelpWord::Intro => "Vim 用字母键在单元格之间移动",
        VimHelpWord::Mode => "点击左下角 Vim 启用，Basic 返回普通模式",
        VimHelpWord::Normal => "移动模式下字母键执行命令",
        VimHelpWord::Safe => "练习表 · 原表不会改变",
        VimHelpWord::Below => "从 Tokyo 下移到 Osaka",
        VimHelpWord::Above => "上移回到 Tokyo",
        VimHelpWord::Arrow => "和方向键一样，无需按 Enter",
        VimHelpWord::Twice => "先按 2 再按 j，下移两行",
        VimHelpWord::First => "连续按两次小写 g",
        VimHelpWord::Slash => "类似 Ctrl+F，在 / 后输入要找的文字",
        VimHelpWord::Swap => ":s/原文/新文/ 替换当前单元格的内容",
        VimHelpWord::Revert => "类似 Ctrl+Z，撤销上次更改",
        VimHelpWord::Quiz => "复习 · 自己查找 Kyoto",
        VimHelpWord::Reveal => "显示提示",
        VimHelpWord::Demo => "点击演示",
        VimHelpWord::AgainLesson => "再次练习",
        VimHelpWord::Back => "返回指南",
    }
}

const fn column_menu(word: ColumnMenuWord) -> &'static str {
    match word {
        ColumnMenuWord::EstimatedDistinct => "不同值（估计）",
        ColumnMenuWord::KeepFirst => "保留首行，显示后续重复行",
        ColumnMenuWord::KeepLast => "保留末行，显示之前的重复行",
        ColumnMenuWord::RecheckDuplicates => "编辑后请重新运行 :duplicates",
        ColumnMenuWord::ReplaceLimit => "超过 1 MiB，无法应用",
        ColumnMenuWord::ReplaceSkipped => "后续编辑中替换结果超过 1 MiB 的单元格将跳过此规则",
        ColumnMenuWord::UnreadDates => "未识别的日期保持原样",
        ColumnMenuWord::TransformEffect => "也影响后续输入 · 保存时清除撤销历史",
        ColumnMenuWord::TransformConfirm => "Enter 应用于整列 · Esc 取消",
        ColumnMenuWord::TransformPreview => "预计更改 / 全部数据行（含隐藏行）· 未应用",
        ColumnMenuWord::Text => "文本",
        ColumnMenuWord::Number => "数值",
        ColumnMenuWord::Empty => "空白单元格",
        ColumnMenuWord::Clear => "清除排序和筛选",
        ColumnMenuWord::Prompt => "输入筛选值",
        ColumnMenuWord::Select => "选择值",
        ColumnMenuWord::Search => "搜索值",
        ColumnMenuWord::SelectAll => "全选",
        ColumnMenuWord::Apply => "应用",
        ColumnMenuWord::Cancel => "取消",
        ColumnMenuWord::Contains => "包含",
        ColumnMenuWord::Equal => "完全匹配",
        ColumnMenuWord::ClearColumn => "清除此列筛选",
        ColumnMenuWord::Blank | ColumnMenuWord::BlankRows => "空白",
        ColumnMenuWord::Limit => "值太多或过长。请输入条件",
        ColumnMenuWord::Scope => "全部行计数",
        ColumnMenuWord::Summary => "列摘要",
        ColumnMenuWord::Visible => "可见行",
        ColumnMenuWord::All => "所有行",
        ColumnMenuWord::DeleteFiltered => "删除筛选行 · 按 Enter 查看行数",
        ColumnMenuWord::DeleteCount => "删除可见的 {0} 行？输入 {0} 后按 Enter · Esc 取消",
        ColumnMenuWord::DeleteLimit => "请先筛选部分行（最多 {0} 行数据）",
        ColumnMenuWord::SaveVisible => "以原格式另存表头和可见行",
        ColumnMenuWord::SaveVisibleLimit => "请先筛选、排序或隐藏行 · 需 1 至 {0} 行可见数据",
        ColumnMenuWord::ColumnView => "设置此列的默认比较方式 · 单元格内容不变",
        ColumnMenuWord::ApplySort => "应用显示顺序 · Ctrl+Z 撤销 · Ctrl+S 保存",
        ColumnMenuWord::ApplySortLimit => "请先对所有行排序（最多 {0} 行数据）",
        ColumnMenuWord::CompareSort => "比较排序方式",
        ColumnMenuWord::Date => "日期",
        ColumnMenuWord::UnreadableLast => "无法读取的值排在最后",
        ColumnMenuWord::Nonempty => "非空单元格",
        ColumnMenuWord::Singletons => "仅出现一次的值",
        ColumnMenuWord::DuplicateRows => "重复行",
        ColumnMenuWord::Missing => "缺失",
        ColumnMenuWord::Distinct => "不同值",
        ColumnMenuWord::Repeated => "重复值",
        ColumnMenuWord::Length => "字符数",
        ColumnMenuWord::InvalidDates => "无效日期",
        ColumnMenuWord::AsNumbers => "按数字查看",
        ColumnMenuWord::Minimum => "最小值",
        ColumnMenuWord::Top => "前5项 · 非空单元格",
        ColumnMenuWord::Maximum => "最大值",
        ColumnMenuWord::SummaryLimit => "达到上限，无法统计重复项和频次",
    }
}

const fn validation(word: ValidationWord) -> &'static str {
    match word {
        ValidationWord::NameMissing => "没有表头为“{0}”的列",
        ValidationWord::NameAmbiguous => "有多个表头为“{0}”的列",
        ValidationWord::Moved => "第 {0} 列 → 第 {1} 列",
        ValidationWord::CheckedAll => "已检查 {0} 行 · 正常 {1}",
        ValidationWord::CheckedFiltered => "已检查 {2} 行中的 {0} 行 · 正常 {1}",
        ValidationWord::Preset => "内置规则",
        ValidationWord::Verified => "文件标注的核对日期",
        ValidationWord::Duplicate => "值重复",
        ValidationWord::HeaderExpected => "第 {0} 列应有的表头",
        ValidationWord::HeaderActual => "当前表头",
        ValidationWord::OutsideCp932 => "CP932 无法表示 · U+{0}",
        ValidationWord::Emoji => "含有表情符号",
        ValidationWord::Unchecked => "尚未检查",
        ValidationWord::NoCheckRow => "请选择检查结果中的一行",
        ValidationWord::Review => "尚未应用 · Enter 检查 · Esc 取消",
        ValidationWord::Saved => "检查规则已保存",
        ValidationWord::Exists => "请先移动现有文件或将其重命名",
        ValidationWord::NoRules => "请先运行 :check",
        ValidationWord::BadFile => "规则或列号无效",
        ValidationWord::BadVersion => "不支持此规则文件",
        ValidationWord::FileLimit => "规则文件上限为 1 MiB",
        ValidationWord::ReadFailed => "无法读取规则",
        ValidationWord::WriteFailed => "无法保存规则",
        ValidationWord::Check => "检查列",
        ValidationWord::Required => "必填",
        ValidationWord::Digits => "3位半角数字",
        ValidationWord::Trim => "检查首尾空格",
        ValidationWord::Combined => "必填、3位半角数字、无首尾空格",
        ValidationWord::Missing => "缺少必填列",
        ValidationWord::Blank => "必填项为空",
        ValidationWord::Space => "首尾有空白",
        ValidationWord::Number => "含非半角数字",
        ValidationWord::Characters => "超过 {0} 个字符",
        ValidationWord::Width => "宽度超过 {0}（全角计 2）",
        ValidationWord::OutsideJis0201 => "超出 JIS X 0201 范围 U+{0}",
        ValidationWord::Pattern => "不符合正则表达式",
        ValidationWord::NotListed => "不在允许值列表中",
        ValidationWord::UnreadableNumber => "无法识别为数字",
        ValidationWord::UnreadableDate => "无法识别为日期",
        ValidationWord::HalfKana => "包含半角片假名",
        ValidationWord::CheckKana => "检查半角片假名",
        ValidationWord::Length => "需要{0}位半角数字",
        ValidationWord::Corrected => "已更正",
        ValidationWord::Previous => "上次检查",
        ValidationWord::Hidden => "隐藏",
    }
}

/// 検査の結果を 2 つのファイルに書き出す段の文（ADR 0053）。
const fn split(word: PaletteSplitWord) -> &'static str {
    match word {
        PaletteSplitWord::Confirm => "在原文件所在文件夹写入两个文件   Enter 写入 / Esc 取消",
        PaletteSplitWord::Counts => "全部 {0} 行 = 范围外 {1} + 正常 {2} + 需确认 {3}",
        PaletteSplitWord::OkFile => "正常的行 → {0}",
        PaletteSplitWord::ReviewFile => "需确认的行 → {0}",
        PaletteSplitWord::Done => "已写入两个文件",
        PaletteSplitWord::NoCheck => "请先运行检查（:check …）",
        PaletteSplitWord::NoFile => "此表尚无文件。请先另存为文件",
        PaletteSplitWord::Exists => "{0} 已存在。未写入任何内容",
        PaletteSplitWord::NoSpace => "可用空间不足。未写入任何内容",
        PaletteSplitWord::Cancelled => "已取消。未写入任何内容",
        PaletteSplitWord::Changed => "原文件在外部被更改。未写入任何内容",
        PaletteSplitWord::Unwritable => "无法写入。未写入任何内容",
        PaletteSplitWord::Unrepresentable => "有些值无法用原编码写入。未写入任何内容",
        PaletteSplitWord::Incomplete => "未完成：已创建 {0}，但未创建 {1}",
        PaletteSplitWord::Recounted => "件数已变化。未写入任何内容。请确认新件数后按 Enter 写入",
        PaletteSplitWord::Undecodable => "第 {0} 行有无法按此编码读取的字节。未写入任何内容",
        PaletteSplitWord::ConfirmRecord => "在原文件所在文件夹写入三个文件   Enter 写入 / Esc 取消",
        PaletteSplitWord::RecordFile => "运行记录 → {0}",
        PaletteSplitWord::RecordRecipe => "记录的步骤：{0}",
        PaletteSplitWord::RecordFormula => "记录的公式：「{0}」= {1}",
        PaletteSplitWord::RecordConditions => "记录的条件：{0}",
        PaletteSplitWord::RecordUnsaved => "原文件的 SHA-256 为已保存的内容，不含未保存的编辑",
        PaletteSplitWord::DoneRecord => "已写入三个文件",
        PaletteSplitWord::ListJoin => "{0}、{1}",
    }
}

/// 書き出しの段の集計の文。
const fn sum(word: PaletteSumWord) -> &'static str {
    match word {
        PaletteSumWord::Line => "{0} [{1}]  {2}",
        PaletteSumWord::LineBare => "{0}  {1}",
        PaletteSumWord::UnitMarked => "{0} {1}",
        PaletteSumWord::NoUnit => "无单位",
        PaletteSumWord::Passed => "正常 {0}（{1} 行）",
        PaletteSumWord::PassedExcluded => "正常 {0}（{1} 行・排除 {2}）",
        PaletteSumWord::Flagged => "待确认 {0}（{1} 行）",
        PaletteSumWord::FlaggedExcluded => "待确认 {0}（{1} 行・排除 {2}）",
        PaletteSumWord::Both => "{0}· {1}",
        PaletteSumWord::Uncountable => "无法计算",
        PaletteSumWord::Syntax => "写法：:check-split sum 4; sum 6 by 5; record（列为 1…{0}）",
        PaletteSumWord::NoColumn => {
            "没有第 {0} 列。列为 1…{1}（:check-split sum 4; sum 6 by 5; record）"
        }
        PaletteSumWord::TooManyUnits => "{0} 的单位超过 20 种。请检查 by 的列。未写入任何内容",
        PaletteSumWord::Rule => "{0} 的计算规则：{1}",
        PaletteSumWord::OkClass => "正常",
        PaletteSumWord::ReviewClass => "待确认",
        PaletteSumWord::Ruled => {
            "{0} {1}（使用 {2} 行・其中零 {3}・排除：空白 {4}・无法测定 {5}・非数字 {6}）"
        }
        PaletteSumWord::RuledZeroed => {
            "{0} {1}（使用 {2} 行・其中零 {3}・其中空白视为 0 {4}・排除：无法测定 {5}・非数字 {6}）"
        }
        PaletteSumWord::Round => {
            "舍入须写全 round 位数 half|down|up each|total 三项（位数 -38…10）"
        }
        PaletteSumWord::Repeated => "{0} 在一个 sum 子句中只能写一次",
        PaletteSumWord::Rate => {
            "换算须与 by 的列一起写成 rate 单位=比率,… to 单位。比率为大于 0 的十进制数"
        }
        PaletteSumWord::RepeatedUnit => "同一单位只能写一次。to 的单位比率为 1，不写在 rate 中",
        PaletteSumWord::Name => {
            "名称中不能使用 ; 和控制字符。含空格、逗号、= 或 \" 的名称请用 \"…\" 括起来"
        }
        PaletteSumWord::SameSum => "列 {0} 在没有规则的情况下合计了两次。只写一次",
    }
}

/// 前の実行の記録と比べる段の文（ADR 0054 の決定 7）。
const fn compare(word: PaletteCompareWord) -> &'static str {
    match word {
        PaletteCompareWord::Same => "结果与之前相同",
        PaletteCompareWord::SourceChanged => "源文件已更改",
        PaletteCompareWord::CountsSame => "行数和合计相同",
        PaletteCompareWord::UnsavedNow => "差异可能来自当前表中未保存的编辑",
        PaletteCompareWord::UnsavedBefore => "差异可能来自生成记录时未保存的编辑",
        PaletteCompareWord::UnsavedBoth => "差异可能来自生成记录时和现在都有的未保存编辑",
        PaletteCompareWord::Unexplained => "相同的输入和条件却得到了不同的结果",
        PaletteCompareWord::MadeDifferently => "之前与现在的步骤或公式不同，结果的差异可能由此造成",
        PaletteCompareWord::Versions => "应用版本：之前 {0} → 现在 {1}",
        PaletteCompareWord::OtherConditions => "按记录中的条件比较，而不是屏幕上的检查",
        PaletteCompareWord::Conditions => "记录的条件：{0}",
        PaletteCompareWord::Totals => "记录的合计指定：{0}",
        PaletteCompareWord::Change => "{0}: {1} → {2}",
        PaletteCompareWord::Unknown => "此版本不认识的项目 {0}: {1}",
        PaletteCompareWord::NoFile => "无法与未保存为文件的表比较。请先另存为文件",
        PaletteCompareWord::NotRecord => "{0} 不是运行记录。未比较",
        PaletteCompareWord::BadRow => "{0} 的第 {1} 行不是项目和值两列。未比较",
        PaletteCompareWord::MissingKey => "{0} 中没有项目 {1}。未比较",
        PaletteCompareWord::RepeatedKey => "{0} 中项目 {1} 出现了两次。未比较",
        PaletteCompareWord::BadValue => "无法读取 {0} 中项目 {1} 的值。未比较",
        PaletteCompareWord::Version => "{0} 的记录格式版本为 {1}，此应用无法比较",
        PaletteCompareWord::Inapplicable => "记录的条件或合计指定无法用于当前表。未比较",
        PaletteCompareWord::TooLarge => "{0} 超过 1 MiB，未读取。未比较",
        PaletteCompareWord::Unreadable => "无法读取 {0}。未比较",
        PaletteCompareWord::Cancelled => "已取消比较",
        PaletteCompareWord::Changed => "源文件在外部被更改。未比较",
    }
}

/// 前の実行の記録と比べる段に出す、記録の項目の呼び名と値。
const fn run_item(word: PaletteRunItemWord) -> &'static str {
    match word {
        PaletteRunItemWord::RecipeName => "所应用步骤的名称",
        PaletteRunItemWord::RecipeVersion => "所应用步骤的格式版本",
        PaletteRunItemWord::RecipeSha256 => "所应用步骤的 SHA-256",
        PaletteRunItemWord::RecipeChanged => "应用步骤后的更改",
        PaletteRunItemWord::Formula => "第 {0} 个公式列「{1}」的公式",
        PaletteRunItemWord::SourceName => "源文件名",
        PaletteRunItemWord::SourceBytes => "源文件大小（字节）",
        PaletteRunItemWord::Unsaved => "未保存的编辑",
        PaletteRunItemWord::Conditions => "检查条件",
        PaletteRunItemWord::Scope => "对象范围",
        PaletteRunItemWord::Totals => "合计指定",
        PaletteRunItemWord::RowsTotal => "全部行",
        PaletteRunItemWord::RowsOutside => "范围外的行",
        PaletteRunItemWord::RowsOk => "正常的行",
        PaletteRunItemWord::RowsReview => "待确认的行",
        PaletteRunItemWord::Fault => "{0} 的违规（{1}）",
        PaletteRunItemWord::Column => "第 {0} 列「{1}」",
        PaletteRunItemWord::ColumnUnit => "{0} [{1}]",
        PaletteRunItemWord::SumTotal => "{0} {1}的合计",
        PaletteRunItemWord::SumRows => "{0} {1}的合计行数",
        PaletteRunItemWord::SumExcluded => "{0} {1}的排除行数",
        PaletteRunItemWord::ClassOk => "正常",
        PaletteRunItemWord::ClassReview => "待确认",
        PaletteRunItemWord::Yes => "有",
        PaletteRunItemWord::No => "无",
        PaletteRunItemWord::ScopeAll => "全部",
        PaletteRunItemWord::ScopeFiltered => "筛选后的行",
        PaletteRunItemWord::Absent => "（无）",
        PaletteRunItemWord::ReasonDigits => "位数",
        PaletteRunItemWord::ReasonCharacters => "字符数上限",
        PaletteRunItemWord::ReasonWidth => "宽度上限",
        PaletteRunItemWord::ReasonJis0201 => "JIS X 0201 之外的字",
        PaletteRunItemWord::ReasonCp932 => "CP932 无法表示的字",
        PaletteRunItemWord::SumZero => "{0} {1}的零值行数",
        PaletteRunItemWord::SumBlank => "{0} {1}的空白行数",
        PaletteRunItemWord::SumBlankZero => "{0} {1}的空白视为 0 的行数",
        PaletteRunItemWord::SumUnmeasured => "{0} {1}的无法测定行数",
        PaletteRunItemWord::SumUnreadable => "{0} {1}的非数字行数",
        PaletteRunItemWord::SumClause => "{0}（第 {1} 个 sum）",
    }
}

/// 版付きの手順（レシピ）を確かめ・当て・保存する段の文（ADR 0052）。
const fn procedure(word: PaletteProcedureWord) -> &'static str {
    match word {
        PaletteProcedureWord::LoadReady => {
            "已检查步骤。表格尚未更改。再按一次 Enter 应用（Esc 停止）"
        }
        PaletteProcedureWord::ResetDisplay => "应用前会先清除当前的筛选、排序、隐藏行和列顺序",
        PaletteProcedureWord::SaveReady => {
            "将把以下步骤写入新文件。再按一次 Enter 写入（Esc 停止）"
        }
        PaletteProcedureWord::Step => "步骤 {0}：{1}",
        PaletteProcedureWord::Column => "“{0}”→ 第 {1} 列",
        PaletteProcedureWord::AddColumns => "为全部 {0} 行添加列",
        PaletteProcedureWord::Counting => "正在计数…",
        PaletteProcedureWord::Shown => "显示 {0} 行，排除 {1} 行（共 {2} 行）",
        PaletteProcedureWord::Checked => "检查的 {0} 行中有 {1} 行待确认",
        PaletteProcedureWord::CountLater => "使用了公式列，行数在应用时计数",
        PaletteProcedureWord::MatchLater => "与另一张表核对，行数在应用时计数",
        PaletteProcedureWord::Output => "计划输出：{0}",
        PaletteProcedureWord::NoOutput => "未写入输出步骤（此表尚未导出）",
        PaletteProcedureWord::Saved => "已保存步骤",
        PaletteProcedureWord::Applied => "已应用步骤。按一次 Ctrl+Z 可撤销公式列",
        PaletteProcedureWord::OutputReady => "按 Enter 开始执行输入框中的导出命令",
        PaletteProcedureWord::Cancelled => "已停止。表格保持应用前的状态",
        PaletteProcedureWord::Stopped => "在步骤 {0} 停止：{1}。表格保持应用前的状态",
        PaletteProcedureWord::Changed => "表格在外部被更改",
        PaletteProcedureWord::Unapplied => "无法应用到表格",
    }
}

/// 手順を読まない・当てない理由（ADR 0052）。
const fn procedure_fault(word: PaletteProcedureFaultWord) -> &'static str {
    match word {
        PaletteProcedureFaultWord::NotProcedure => {
            "{0} 不是步骤文件（开头不是 NeNe Ledger procedure 1）"
        }
        PaletteProcedureFaultWord::Version => "{0} 是步骤版本 {1}，此应用无法读取",
        PaletteProcedureFaultWord::Unknown => "无法读取这段文字：{0}",
        PaletteProcedureFaultWord::Number => "列须按标题名称书写，不能用编号：{0}",
        PaletteProcedureFaultWord::Missing => "没有标题为“{0}”的列",
        PaletteProcedureFaultWord::Ambiguous => "标题为“{0}”的列有 2 个以上",
        PaletteProcedureFaultWord::Repeated => "这种步骤只能写一次",
        PaletteProcedureFaultWord::NameTaken => "公式列名称“{0}”与已有标题相同",
        PaletteProcedureFaultWord::Formula => "无法读取公式：{0}",
        PaletteProcedureFaultWord::NoHeader => "只能应用于标题行恰为 1 行的表格",
        PaletteProcedureFaultWord::NoOther => "未打开用于核对的另一张表。请先并排打开两张表",
        PaletteProcedureFaultWord::NeedsChecks => "写入两个文件需要检查步骤",
        PaletteProcedureFaultWord::ReadOnly => "无法向只读表格添加公式列",
        PaletteProcedureFaultWord::Busy => "表格仍在准备或编辑中。请稍候再按 Enter",
        PaletteProcedureFaultWord::Empty => "{0} 中没有步骤",
        PaletteProcedureFaultWord::NothingToSave => {
            "还没有可保存的步骤。请先执行检查、筛选、排序、公式列、核对或导出中的任意一项"
        }
        PaletteProcedureFaultWord::Extension => "步骤文件名以 .nlrecipe 结尾",
        PaletteProcedureFaultWord::TooLarge => "{0} 超过 1 MiB，未读取",
        PaletteProcedureFaultWord::Unreadable => "无法读取 {0}",
        PaletteProcedureFaultWord::Exists => "{0} 已存在，未替换",
        PaletteProcedureFaultWord::Unwritable => "无法写入 {0}",
        PaletteProcedureFaultWord::Unsupported => "屏幕上的 {0} 无法写成步骤。未保存",
        PaletteProcedureFaultWord::FormulaRows => "无法添加公式列。{0}",
        PaletteProcedureFaultWord::NoRowsLeft => "应用行条件后没有剩余的行，因此无法应用列的排列",
        PaletteProcedureFaultWord::OutputScope => {
            "导出的行范围 {0} 需要生成它的步骤（visible 需要检查、筛选或排序，selection 需要列的排列）"
        }
    }
}

/// 複数の列でまとめて集計する段の文（ADR 0055 の決定 2）。
const fn group(word: PaletteGroupWord) -> &'static str {
    match word {
        PaletteGroupWord::Syntax => {
            "写法：:group by 2, 3 month; sum 5（分组列 1～8 个，列为 1…{0}，日期可写 year|month|day）"
        }
        PaletteGroupWord::NoColumn => "没有第 {0} 列。列为 1…{1}（:group by 2, 3 month; sum 5）",
        PaletteGroupWord::Scope => "范围：{0} · 对象 {1} 行／全部 {2} 行 · {3} 组",
        PaletteGroupWord::ScopeAll => "全部行",
        PaletteGroupWord::ScopeShown => "显示中的行（已筛选）",
        PaletteGroupWord::Export => "写出到 {0}  ↵",
        PaletteGroupWord::Confirm => "将新建 {0}（{1} 组，{2} 行）。再按一次 Enter 写出",
        PaletteGroupWord::Exists => "{0} 已存在。不会替换",
        PaletteGroupWord::Written => "已写出 {0}（{1} 行）",
        PaletteGroupWord::Failed => "无法写出 {0}。未创建任何文件",
        PaletteGroupWord::Entry => "{0}  —  {1} 行  ↵",
        PaletteGroupWord::Blank => "（空白）",
        PaletteGroupWord::Missing => "（无单元格）",
        PaletteGroupWord::Unreadable => "（无法读作日期）",
        PaletteGroupWord::Sum => {
            "合计 {0} · 平均 {1}（使用 {2} 件，其中为零 {3} · 排除：空白 {4}，无法测定 {5}，无法读作数字 {6}）"
        }
        PaletteGroupWord::SumZeroed => {
            "合计 {0} · 平均 {1}（使用 {2} 件，其中为零 {3}，空白视为 0 的 {4} · 排除：无法测定 {5}，无法读作数字 {6}）"
        }
        PaletteGroupWord::NoAverage => "无",
        PaletteGroupWord::TooManyGroups => "分组超过 10,000 个。请减少分组列或先筛选。未显示结果",
        PaletteGroupWord::TooManyUnits => {
            "{0} 在一个组中的单位超过 20 种。请检查 by 列。未显示结果"
        }
        PaletteGroupWord::Stale => "计数后表格已更改。这些件数不是当前表格的。按 Enter 重新计数",
        PaletteGroupWord::NoRows => "没有要计数的行",
    }
}
