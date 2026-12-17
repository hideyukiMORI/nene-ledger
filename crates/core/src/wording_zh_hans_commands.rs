//! 文言の表: 简体中文の操作の名前（ADR 0011 の決定 2）。

use crate::command_word::CommandWord;
use crate::edit_command_word::EditCommandWord;
use crate::file_command_word::FileCommandWord;
use crate::find_command_word::FindCommandWord;
use crate::help_command_word::HelpCommandWord;
use crate::move_command_word::MoveCommandWord;
use crate::reading_command_word::ReadingCommandWord;
use crate::rows_columns_command_word::RowsColumnsCommandWord;
use crate::view_command_word::ViewCommandWord;

/// 操作の語 `word` の简体中文の名前。
pub(crate) const fn text(word: CommandWord) -> &'static str {
    match word {
        CommandWord::File(word) => file(word),
        CommandWord::Find(word) => find(word),
        CommandWord::Edit(word) => edit(word),
        CommandWord::RowsColumns(word) => rows_columns(word),
        CommandWord::MoveSelect(word) => moving(word),
        CommandWord::Reading(word) => reading(word),
        CommandWord::View(word) => view(word),
        CommandWord::Help(word) => help(word),
    }
}

/// 「ファイル」の区分の操作の名前。
const fn file(word: FileCommandWord) -> &'static str {
    match word {
        FileCommandWord::OpenFile => "打开文件…",
        FileCommandWord::Save => "保存更改",
        FileCommandWord::Reload => "重新读取文件",
        FileCommandWord::SaveAs => "另存为",
        FileCommandWord::ExportAs => "以其他格式导出…",
        FileCommandWord::NewTable => "新建表格",
    }
}

/// 「探す・置き換える」の区分の操作の名前。
const fn find(word: FindCommandWord) -> &'static str {
    match word {
        FindCommandWord::Find => "查找（按显示的值）",
        FindCommandWord::FindNext => "查找下一个",
        FindCommandWord::FindPrevious => "查找上一个",
        FindCommandWord::Replace => "查找并替换",
        FindCommandWord::NextRaggedRow => "转到下一个有问题的行",
        FindCommandWord::PreviousRaggedRow => "转到上一个有问题的行",
        FindCommandWord::EncodingIssues => "字符编码问题列表…",
        FindCommandWord::Problems => "问题列表…",
        FindCommandWord::GoToUnclosedQuote => "转到引号未闭合的行",
    }
}

/// 「編集」の区分の操作の名前。
const fn edit(word: EditCommandWord) -> &'static str {
    match word {
        EditCommandWord::Undo => "撤销",
        EditCommandWord::Redo => "重做",
        EditCommandWord::Copy => "复制所选区域",
        EditCommandWord::Cut => "剪切所选区域（粘贴前保留原内容）",
        EditCommandWord::ToggleReadOnly => "切换只读",
    }
}

/// 「行と列」の区分の操作の名前。
const fn rows_columns(word: RowsColumnsCommandWord) -> &'static str {
    match word {
        RowsColumnsCommandWord::InsertRowsAbove => "在上方插入行",
        RowsColumnsCommandWord::InsertRowsBelow => "在下方插入行",
        RowsColumnsCommandWord::AppendRow => "在末尾添加行",
        RowsColumnsCommandWord::DuplicateRows => "复制行（在下方添加相同的行）",
        RowsColumnsCommandWord::DuplicateColumns => "复制列（在右侧添加相同的列）",
        RowsColumnsCommandWord::RenameColumn => "重命名列（直接编辑表头）",
        RowsColumnsCommandWord::SplitColumn => "拆分列…",
        RowsColumnsCommandWord::JoinColumns => "合并列…",
        RowsColumnsCommandWord::FormulaColumn => "用公式新建列…",
        RowsColumnsCommandWord::ExportFormulas => "导出公式…",
        RowsColumnsCommandWord::ImportFormulas => "导入公式…",
        RowsColumnsCommandWord::RemoveRows => "删除行",
        RowsColumnsCommandWord::InsertColumnsLeft => "在左侧插入列",
        RowsColumnsCommandWord::InsertColumnsRight => "在右侧插入列",
        RowsColumnsCommandWord::RemoveColumns => "删除列",
        RowsColumnsCommandWord::EditRecord => "按原始文本编辑此行",
        RowsColumnsCommandWord::SplitCheckResult => "将检查结果写入两个文件…",
        RowsColumnsCommandWord::LoadRecipe => "读取并应用步骤…",
        RowsColumnsCommandWord::SaveRecipe => "保存当前步骤…",
        RowsColumnsCommandWord::GroupRows => "按多列分组汇总…",
        RowsColumnsCommandWord::CompareRunRecord => "与之前的运行记录比较…",
        RowsColumnsCommandWord::TrimExtraCells => "删除此行超出表头的单元格",
        RowsColumnsCommandWord::MoveColumnsLeft => "将所选列左移",
        RowsColumnsCommandWord::MoveColumnsRight => "将所选列右移",
        RowsColumnsCommandWord::ResetColumns => "恢复列的顺序",
        RowsColumnsCommandWord::ResetWidths => "恢复列宽",
        RowsColumnsCommandWord::FreezeColumns => "冻结到光标所在列",
        RowsColumnsCommandWord::UnfreezeColumns => "取消冻结列",
    }
}

/// 「移動と選択」の区分の操作の名前。
const fn moving(word: MoveCommandWord) -> &'static str {
    match word {
        MoveCommandWord::Top => "转到表格开头",
        MoveCommandWord::Bottom => "转到表格末尾",
        MoveCommandWord::GoTo => "转到行…",
        MoveCommandWord::JumpByLabels => "按标签跳转",
        MoveCommandWord::SelectAll => "选择所有单元格",
        MoveCommandWord::SelectRows => "选择整行",
        MoveCommandWord::SelectColumns => "选择整列",
    }
}

/// 「読み方・文字コード」の区分の操作の名前。
const fn reading(word: ReadingCommandWord) -> &'static str {
    match word {
        ReadingCommandWord::ChooseDialect => "从检测到的候选格式中选择并重新打开…",
        ReadingCommandWord::ChooseEncoding => "选择字符编码并重新打开…",
        ReadingCommandWord::ChooseDelimiter => "选择分隔符并重新打开…",
        ReadingCommandWord::ChooseQuoting => "选择引号处理方式并重新打开…",
        ReadingCommandWord::ChooseUnclosedQuote => "选择未闭合引号的读取方式并重新打开…",
        ReadingCommandWord::ChooseHeader => "选择表头行…",
    }
}

/// 「表示」の区分の操作の名前。
const fn view(word: ViewCommandWord) -> &'static str {
    match word {
        ViewCommandWord::CloseDetail => "关闭详情窗格",
        ViewCommandWord::OpenDetail => "打开详情窗格",
        ViewCommandWord::ZoomIn => "放大文字",
        ViewCommandWord::ZoomOut => "缩小文字",
        ViewCommandWord::ZoomReset => "恢复文字大小",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::SideBySide) => "左右拆分",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Stacked) => "上下拆分",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::OpenOther) => {
            "在另一窗格中打开其他文件…"
        }
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Switch) => "切换窗格",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::ToggleSync) => "切换同步滚动",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Close) => "关闭当前窗格",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Enlarge) => "放大此窗格",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Shrink) => "缩小此窗格",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Equalize) => "使窗格大小相同",
        ViewCommandWord::ToggleFullscreen => "切换全屏",
        ViewCommandWord::ToggleFocusMotion => "切换光标动画",
        ViewCommandWord::ChooseTheme => "选择配色…",
        ViewCommandWord::ChooseLanguage => "选择显示语言 (Language)…",
    }
}

/// 「ヘルプ」の区分の操作の名前。
const fn help(word: HelpCommandWord) -> &'static str {
    match word {
        HelpCommandWord::VimHelp => "Vim 操作指南与练习…",
        HelpCommandWord::ShowKeys => "查看快捷键列表…",
        HelpCommandWord::ShowAbout => "关于此应用…",
    }
}
