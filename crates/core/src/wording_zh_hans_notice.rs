//! 文言の表: 简体中文の知らせ（操作の結果・状態の行の右側）（ADR 0011 の決定 2）。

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

/// 語 `word` の简体中文の型紙。
pub(crate) const fn text(word: NoticeWord) -> &'static str {
    match word {
        NoticeWord::SettingsUnsaved => "无法保存设置（仅在本次运行中有效）",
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
        NoticeFindWord::HeaderProblemAt => "表头第 {0} 行有问题（按 F8 转到下一个）",
        NoticeFindWord::Wrapped => "已查找到表格尽头，并从另一端继续找到",
        NoticeFindWord::NotFound => "未找到",
        NoticeFindWord::Stopped => "已停止查找",
        NoticeFindWord::Failed => "无法读取文件，已停止查找",
        NoticeFindWord::NothingToRepeat => "没有可继续查找的内容（按 Ctrl+F 查找）",
        NoticeFindWord::BrokenPattern => "正则表达式有误，未进行查找（按 Alt+R 改为按字面查找）",
        NoticeFindWord::EditedStructure => "有未保存的更改。保存后将重新检查",
        NoticeFindWord::NoRagged => "未找到符合条件的行",
        NoticeFindWord::NoShape => "无法确定表头的列数，因此无法比较列数",
        NoticeFindWord::NoUnclosedQuote => "尚未发现未闭合的引号（索引建立完成后才能确定）",
    }
}

/// 置き換えた結果の知らせ。
const fn replace(word: NoticeReplaceWord) -> &'static str {
    match word {
        NoticeReplaceWord::Replaced => "已替换 {0} 个单元格{1}（按 Ctrl+Z 撤销）",
        NoticeReplaceWord::NothingToReplace => "没有可替换的单元格{0}",
        NoticeReplaceWord::TooMany => "超过 100 万个单元格，未进行替换（请缩小范围或条件）",
        NoticeReplaceWord::Changed => "统计期间表格已更改，未进行替换（请重新统计）",
        NoticeReplaceWord::Stopped => "已取消替换",
        NoticeReplaceWord::Failed => "无法读取文件，已取消替换",
        NoticeReplaceWord::SkippedNote => "，已跳过在 1 MiB 处截断的 {0} 行，因为看不到完整的值",
    }
}

/// 貼り付けと切り取りの知らせ。
const fn paste(word: NoticePasteWord) -> &'static str {
    match word {
        NoticePasteWord::Cut => "已剪切 {0} 行 × {1} 列（粘贴前保留原内容 · 按 Esc 取消）",
        NoticePasteWord::Unread => "无法从文件读取粘贴位置的行，未进行粘贴",
        NoticePasteWord::CutManyRanges => "无法剪切不相邻的区域（请选择一个区域）",
        NoticePasteWord::TooLarge => "粘贴的内容过大，未进行粘贴（最多 100 万个单元格、64 MiB）",
        NoticePasteWord::AwaitIndex => {
            "粘贴可能会超出表格末尾，请在行数统计完成后再粘贴（目前只统计到可见的部分）"
        }
        NoticePasteWord::Pasted => "已粘贴 {0} 行 × {1} 列",
        NoticePasteWord::Moved => "已移动 {0} 行 × {1} 列",
        NoticePasteWord::AddedColumns => "{0}（已添加 {1} 列）",
        NoticePasteWord::AddedRows => "{0}（已添加 {1} 行）",
        NoticePasteWord::AddedBoth => "{0}（已添加 {1} 行和 {2} 列）",
    }
}

/// コピーの知らせ。
const fn copy(word: NoticeCopyWord) -> &'static str {
    match word {
        NoticeCopyWord::Copied => "已复制 {0} 行 × {1} 列",
        NoticeCopyWord::CopiedCut => "已复制 {0} 行 × {1} 列（其中 {2} 行的值在 1 MiB 处被截断）",
        NoticeCopyWord::TooLarge => "所选区域过大，未进行复制",
        NoticeCopyWord::LooksBinary => "这似乎不是文本文件（含有 NUL 字节）",
        NoticeCopyWord::RangesNotAligned => "不相邻的区域只有在行或列对齐时才能复制",
        NoticeCopyWord::AwaitsIndex => "请等到文件末尾的行数统计完成后再复制（正在建立索引）",
        NoticeCopyWord::Failed => "无法复制到剪贴板",
        NoticeCopyWord::Nothing => "没有可复制的行",
    }
}

/// 表示と窓の知らせ。
const fn view(word: NoticeViewWord) -> &'static str {
    match word {
        NoticeViewWord::Zoom => "文字大小 {0}%",
        NoticeViewWord::FocusMotionOn => "光标动画：开",
        NoticeViewWord::FocusMotionOff => "光标动画：关",
        NoticeViewWord::Theme => "配色 {0}（{1} / {2}）",
        NoticeViewWord::FrozenOff => "已取消冻结列",
        NoticeViewWord::Frozen => "已冻结左侧 {0} 列（横向滚动时保留）",
        NoticeViewWord::NewWindowFailed => "无法打开新表格的窗口",
        NoticeViewWord::DropInPane => "将文件拖放到此窗口，在另一窗格中打开",
        NoticeViewWord::NoFileChooser => {
            "此处无法显示文件选择对话框。请将要打开的文件拖放到窗口，或在启动时指定"
        }
    }
}

/// 編集と読み取り専用の知らせ。
const fn edit(word: NoticeEditWord) -> &'static str {
    match word {
        NoticeEditWord::Undone => "已撤销（{0} 个单元格）",
        NoticeEditWord::Redone => "已重做（{0} 个单元格）",
        NoticeEditWord::NothingToUndo => "没有可撤销的操作",
        NoticeEditWord::NothingToRedo => "没有可重做的操作",
        NoticeEditWord::CutRecord => {
            "无法修改在 1 MiB 处截断的行中的单元格（读不到整行，保存时无法还原）"
        }
        NoticeEditWord::MissingCell => "这一行没有此列的单元格",
        NoticeEditWord::NoHeaderToRename => {
            "没有表头行，无法修改列名（可在命令面板的“选择表头行…”中指定）"
        }
        NoticeEditWord::TrimNoShape => "无法确定表头的列数，因此无法判断多余的单元格",
        NoticeEditWord::TrimNone => "这一行没有超出表头的单元格",
        NoticeEditWord::Trimmed => {
            "已删除超出表头的 {0} 个单元格（按 Ctrl+Z 撤销 · 保存后该行会变短）"
        }
        NoticeEditWord::ReadOnlyOn => "已设为只读（不执行更改表格的操作）",
        NoticeEditWord::ReadOnlyOff => "已取消只读",
        NoticeEditWord::ReadOnlyRefused => {
            "当前为只读。如需修改，请按 Ctrl+Shift+P 用“切换只读”解除"
        }
        NoticeEditWord::OpenedLocked => "其他应用（如 Excel）正在使用此文件，因此以只读方式打开",
        NoticeEditWord::OpenedDenied => "没有写入权限，因此以只读方式打开",
    }
}

/// 保存の知らせ。
const fn save(word: NoticeSaveWord) -> &'static str {
    match word {
        NoticeSaveWord::NothingToSave => "没有更改，未进行保存",
        NoticeSaveWord::StillSaving => "正在保存。完成之前无法修改",
        NoticeSaveWord::ReopenFailed => "已保存，但无法重新打开，显示的仍是保存前的内容",
        NoticeSaveWord::Saved => "已保存（{0} 个单元格 · 保持 {1}）",
        NoticeSaveWord::SavedArranged => "已保存（{0} 个单元格 · 行和列的顺序也已保存 · 保持 {1}）",
        NoticeSaveWord::SavedPlain => "已保存",
        NoticeSaveWord::Unrepresentable => {
            "{0} 的“{1}”U+{2} 无法用 {3} 表示，因此无法保存（修改后按 Ctrl+S · 已修改的值仍保留）"
        }
        NoticeSaveWord::UnrepresentableMany => {
            "{0} 的“{1}”U+{2} 无法用 {3} 表示，因此无法保存（含此字符的单元格 {4} · 修改后按 Ctrl+S · 已修改的值仍保留）"
        }
    }
}

/// 保存できなかった理由の知らせ。
const fn save_problem(word: NoticeSaveProblemWord) -> &'static str {
    match word {
        NoticeSaveProblemWord::ChangedOutside => "文件在打开后已被其他应用更改，因此未覆盖",
        NoticeSaveProblemWord::Locked => "其他应用正在使用此文件，因此无法保存",
        NoticeSaveProblemWord::Unrepresentable => "“{0}”无法用文件的字符编码表示，因此无法保存",
        NoticeSaveProblemWord::HardLinked => "文件带有硬链接，因此未保存",
        NoticeSaveProblemWord::NoSpace => {
            "保存位置的可用空间不足，因此没有保存（需要 {0}，可用 {1}）"
        }
        NoticeSaveProblemWord::Interrupted => {
            "替换文件时中途停止。新内容保留在同一文件夹的 .nene-ledger-*.tmp 中"
        }
        NoticeSaveProblemWord::Unplannable => "无法读取已修改的行，因此无法保存",
        NoticeSaveProblemWord::Cancelled => "已取消保存。文件保持原样",
        NoticeSaveProblemWord::Untitled => "新表格还没有文件。请按 Ctrl+Shift+S 另存为",
        NoticeSaveProblemWord::Other => "无法保存",
        NoticeSaveProblemWord::Kept => "{0}（已修改的值仍保留）",
        NoticeSaveProblemWord::KeptLocked => {
            "{0}（已修改的值仍保留 · 关闭该应用后按 Ctrl+S · 另存为按 Ctrl+Shift+S）"
        }
        NoticeSaveProblemWord::Bytes => "{0} 字节",
    }
}

/// 読み方と判別の知らせ。
const fn reading(word: NoticeReadingWord) -> &'static str {
    match word {
        NoticeReadingWord::NeedsFile => "新表格无法更改读取方式（请先另存为文件）",
        NoticeReadingWord::NeedsSave => "有更改时无法更改读取方式（请先按 Ctrl+S 保存）",
        NoticeReadingWord::MemoryChanged => "原文件已更改，因此未使用记住的读取方式，改为自动检测",
        NoticeReadingWord::MemoryUnavailable => {
            "无法读取记住的读取方式，因此改为自动检测（不更改设置）"
        }
        NoticeReadingWord::MemoryUnsaved => "无法记住读取方式（对表格的操作已完成）",
        NoticeReadingWord::BothUnsure => {
            "字符编码和格式不确定（以 {0} 打开）· Ctrl+Shift+P →“字符编码”/“检测”"
        }
        NoticeReadingWord::EncodingUnsure => {
            "字符编码不确定（以 {0} 打开）· 按 Ctrl+Shift+P →“字符编码”重新选择"
        }
        NoticeReadingWord::QuotingUnsure => {
            "{0}已确定，但引号的读取方式不确定（以 {1} 打开，也可能是 {2}）· 重新选择请按 Ctrl+Shift+P →“检测”"
        }
        NoticeReadingWord::DialectUnsureRival => {
            "格式不确定（以 {0} 打开，也可能是 {1}）· 重新选择请按 Ctrl+Shift+P →“检测”"
        }
        NoticeReadingWord::DialectUnsure => {
            "格式不确定（以 {0} 打开）· 重新选择请按 Ctrl+Shift+P →“检测”"
        }
        NoticeReadingWord::DialectName => "{0}、{1}",
    }
}

/// 行の足し消しの知らせ。
const fn rows(word: NoticeRowsWord) -> &'static str {
    match word {
        NoticeRowsWord::Inserted => "已添加 {0} 行",
        NoticeRowsWord::Duplicated => "已复制出 {0} 行（按 Ctrl+Z 撤销）",
        NoticeRowsWord::Moved => "已移动 {0} 行（按 Ctrl+Z 撤销）",
        NoticeRowsWord::Removed => "已删除 {0} 行（按 Ctrl+Z 撤销）",
        NoticeRowsWord::Undone => "已撤销（{0} 行）",
        NoticeRowsWord::Redone => "已重做（{0} 行）",
        NoticeRowsWord::Unread => "无法读取行，已中止操作",
        NoticeRowsWord::TooMany => "行数过多，无法执行此操作（最多 {0} 行）",
        NoticeRowsWord::AwaitIndex => "表格末尾要在行数确定后才能操作（正在建立索引）",
    }
}

/// 列の足し消しの知らせ。
const fn columns(word: NoticeColumnsWord) -> &'static str {
    match word {
        NoticeColumnsWord::FormulaRewritten => "已重写公式列（{0} 行 · Ctrl+Z 撤销）",
        NoticeColumnsWord::FormulaReason => "{0} {1}",
        NoticeColumnsWord::FormulaNameTaken => "已有同名的列（请换一个名称）",
        NoticeColumnsWord::FormulaText => "公式：{0}",
        NoticeColumnsWord::FormulaWritten => "已在右侧添加公式列（{0} 行 · Ctrl+Z 撤销）",
        NoticeColumnsWord::FormulaBlank => "结果为空 {0} 行（{1}）",
        NoticeColumnsWord::FormulaPercent => "将 % 读作数字 {0} 行",
        NoticeColumnsWord::UnreadableFormula => "无法读取公式（请看输入框下方的说明）",
        NoticeColumnsWord::Inserted => "已添加 {0} 列",
        NoticeColumnsWord::Removed => "已删除 {0} 列（按 Ctrl+Z 撤销）",
        NoticeColumnsWord::Undone => "已撤销（{0} 列）",
        NoticeColumnsWord::Redone => "已重做（{0} 列）",
        NoticeColumnsWord::Reordered => "调换过的列不相邻，无法添加或删除列（请先“恢复列的顺序”）",
        NoticeColumnsWord::KeepOne => "不能删除所有列",
        NoticeColumnsWord::Moved => "已移动 {0} 列（按 Ctrl+Z 撤销）",
        NoticeColumnsWord::Duplicated => "已复制出 {0} 列（按 Ctrl+Z 撤销）",
        NoticeColumnsWord::FormulaAwaitIndex => "索引完成后可使用计算列",
        NoticeColumnsWord::FormulaView => "请取消排序和筛选并显示所有行，再使用计算列",
        NoticeColumnsWord::FormulaLimit => "计算列最多支持 {1} 行，含表头和前言共 {0} 行",
        NoticeColumnsWord::AwaitIndex => {
            "列的复制、拆分、合并要在行数确定后才能进行（正在建立索引）"
        }
        NoticeColumnsWord::Split => {
            "已拆分列，并在右侧添加了 {0} 列（原来的列仍保留 · 按 Ctrl+Z 撤销）"
        }
        NoticeColumnsWord::Joined => {
            "已合并 {0} 列，并在右侧添加了 1 列（原来的列仍保留 · 按 Ctrl+Z 撤销）"
        }
        NoticeColumnsWord::SplitNeedsOne => "一次只能拆分 1 列（请选择一列）",
        NoticeColumnsWord::JoinNeedsTwo => {
            "请选择相邻的 2 列以上进行合并（单击列的表头，再按住 Shift 单击相邻的列）"
        }
        NoticeColumnsWord::UnreadableSplit => {
            "无法识别拆分方式（请输入分隔符 · 正则表达式须能匹配拆分位置 · 固定宽度请写成 3,5 的形式）"
        }
        NoticeColumnsWord::NothingSplits => "按这种拆分方式，任何一行的值都不会被拆分（未添加列）",
    }
}

/// 外からの変更と読み直しの知らせ。
const fn outside(word: NoticeOutsideWord) -> &'static str {
    match word {
        NoticeOutsideWord::Changed => "文件已在外部更改 · 按 F5 重新读取",
        NoticeOutsideWord::ChangedEdited => {
            "文件已在外部更改 · 已修改的值仍保留 · 若要放弃并重新读取请按 F5"
        }
        NoticeOutsideWord::Missing => "找不到文件（已被删除或移动）· 放回后按 F5 重新读取",
        NoticeOutsideWord::MissingEdited => "找不到文件（已被删除或移动）· 已修改的值仍保留",
        NoticeOutsideWord::DiscardToReload => {
            "若要放弃已修改的值并重新读取，请再按一次 F5（按其他键取消）"
        }
        NoticeOutsideWord::Reloaded => "已重新读取（读取方式不变）",
        NoticeOutsideWord::ReloadFailed => "无法重新读取（打不开文件）。表格保持原样",
        NoticeOutsideWord::NothingToReload => "新表格没有可重新读取的文件",
    }
}

/// 書き出しの知らせ。
const fn export(word: NoticeExportWord) -> &'static str {
    match word {
        NoticeExportWord::Written => "已导出（{0}）· 当前文件保持不变",
        NoticeExportWord::Busy => "正在导出。完成之前无法修改",
        NoticeExportWord::Unrepresentable => {
            "有 {1} 个单元格含有无法用 {0} 表示的字符，因此未导出（已转到第一个此类单元格）"
        }
        NoticeExportWord::SameFile => "导出的目标与当前文件相同。请选择其他名称（未导出）",
        NoticeExportWord::Cancelled => "已取消导出。未创建目标文件",
        NoticeExportWord::NoSpace => "导出位置的可用空间不足，因此没有导出（需要 {0}，可用 {1}）",
        NoticeExportWord::Locked => "其他应用正在使用导出的目标文件，因此无法导出（请关闭后重试）",
        NoticeExportWord::ChangedOutside => "导出期间文件在外部发生了更改，因此已停止导出",
        NoticeExportWord::Unplannable => "存在无法读取或过长的行，因此无法导出",
        NoticeExportWord::Failed => "无法导出",
    }
}

/// 選んだ範囲の集計の文。
const fn totals(word: NoticeTotalsWord) -> &'static str {
    match word {
        NoticeTotalsWord::Estimate => "估计",
        NoticeTotalsWord::DetailLimit => "超出统计上限",
        NoticeTotalsWord::Selection => "选定区域",
        NoticeTotalsWord::ChooseCells => "请选择范围或列",
        NoticeTotalsWord::Counting => "正在汇总 {0}%（按 Esc 停止）",
        NoticeTotalsWord::Stopped => "已停止汇总",
        NoticeTotalsWord::Failed => "无法汇总",
        NoticeTotalsWord::Truncated => "无法读取长行的全部内容，因此无法汇总",
        NoticeTotalsWord::RaggedHead => "列数不同的行",
        NoticeTotalsWord::RaggedRows => "列数不同的行：{0}",
        NoticeTotalsWord::Count => "计数 {0}",
        NoticeTotalsWord::AllRows => "{0}（所有行）",
        NoticeTotalsWord::VisibleRows => "{0}（可见行）",
        NoticeTotalsWord::Numbers => "数值 {0} 个",
        NoticeTotalsWord::NoNumbers => "无数值",
        NoticeTotalsWord::MixedCurrencies => "⚠ 日元和美元混在一起",
        NoticeTotalsWord::Sum => "求和 {0}",
        NoticeTotalsWord::Overflow => "溢出",
        NoticeTotalsWord::Median => "中位数 {0}",
        NoticeTotalsWord::Quartile => "第{0}四分位数 {1}",
        NoticeTotalsWord::Histogram => "直方图",
        NoticeTotalsWord::QuartileLimit => "精确四分位数与直方图最多支持 {0} 个数值",
        NoticeTotalsWord::Average => "平均值 {0}",
        NoticeTotalsWord::Range => "范围 {0}～{1}",
        NoticeTotalsWord::Rewritten => "按其他格式读取 {0}",
        NoticeTotalsWord::NotNumbers => "非数值 {0}",
        NoticeTotalsWord::Empties => "空值 {0}",
    }
}

/// 式のファイルの知らせ。
const fn sheet(word: NoticeSheetWord) -> &'static str {
    match word {
        NoticeSheetWord::NoFormulas => "没有用公式创建的列",
        NoticeSheetWord::Empty => "公式文件中没有公式",
        NoticeSheetWord::Form => "无法读取公式文件的第 {0} 行（请写成“名称 = 公式”）",
        NoticeSheetWord::Name => "公式文件第 {0} 行：已有同名的列",
        NoticeSheetWord::Formula => "无法读取公式文件第 {0} 行的公式：{1}",
        NoticeSheetWord::Cycle => "公式文件第 {0} 行存在循环引用",
        NoticeSheetWord::Read => "已从公式文件添加 {0} 列（Ctrl+Z 撤销）",
        NoticeSheetWord::Written => "已导出 {0} 个公式",
        NoticeSheetWord::Unwritable => "无法写入公式文件",
        NoticeSheetWord::TooLarge => "公式文件过大，无法导出",
        NoticeSheetWord::Unreadable => "无法读取公式文件（UTF-8 文本，最多 1 MB）",
        NoticeSheetWord::Source => "不能把公式导出到已打开的表格文件",
    }
}
