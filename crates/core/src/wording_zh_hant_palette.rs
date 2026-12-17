//! 文言の表: 繁體中文のパレット（見出し・欄の案内・段の文）（ADR 0011 の決定 2）。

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

/// 語 `word` の繁體中文の型紙。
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
        PaletteHeadingWord::File => "檔案",
        PaletteHeadingWord::Find => "尋找及取代",
        PaletteHeadingWord::Edit => "編輯",
        PaletteHeadingWord::RowsColumns => "列與欄",
        PaletteHeadingWord::MoveSelect => "移動與選取",
        PaletteHeadingWord::Reading => "讀取方式與編碼（出現亂碼時）",
        PaletteHeadingWord::View => "檢視",
        PaletteHeadingWord::Help => "說明",
        PaletteHeadingWord::Categories => "依分類選擇",
    }
}

/// 欄が空のときの案内。
const fn field(word: PaletteFieldWord) -> &'static str {
    match word {
        PaletteFieldWord::Commands => "輸入想做的事來尋找（例：儲存、取代、編碼）",
        PaletteFieldWord::GoTo => "列號（例：1200，同時選欄則 1200,3）",
        PaletteFieldWord::Find => "要尋找的文字（Enter 下一個，Shift+Enter 上一個）",
        PaletteFieldWord::SavePath => "儲存位置的檔案路徑（例：/srv/data/表.csv）",
        PaletteFieldWord::ExportPath => "匯出位置的檔案路徑（例：/srv/data/表-匯出.csv）",
        PaletteFieldWord::RoundtripSave => "要繼續儲存嗎？（↑ ↓ 選擇，Enter 確定）",
        PaletteFieldWord::RoundtripExport => "要繼續匯出嗎？（↑ ↓ 選擇，Enter 確定）",
        PaletteFieldWord::Export => "選擇匯出格式（↑ ↓ 選項目 · ← → 改值）",
        PaletteFieldWord::Keys => "依按鍵或操作名稱篩選（例：ctrl, shift, 複製）",
        PaletteFieldWord::About => "關於此應用程式（Esc 關閉）",
        PaletteFieldWord::Problems => "問題清單（Enter 跳到第一列）",
        PaletteFieldWord::EncodingIssues => "編碼問題（Enter 跳至，Esc 中止）",
        PaletteFieldWord::Themes => "用英文字母輸入配色名稱（例：solarized）",
        PaletteFieldWord::Candidates => "用英文字母篩選（例：tab, comma）。依偵測分數由高到低",
    }
}

/// 式で列を作る段の文。
const fn formula(word: PaletteFormulaWord) -> &'static str {
    match word {
        PaletteFormulaWord::Argument => "{0} · 第 {1} 個引數 · {2}",
        PaletteFormulaWord::Condition => "條件",
        PaletteFormulaWord::WhenTrue => "為真時的值",
        PaletteFormulaWord::WhenFalse => "為假時的值",
        PaletteFormulaWord::Number => "數值",
        PaletteFormulaWord::Digits => "捨入位數",
        PaletteFormulaWord::Value => "值",
        PaletteFormulaWord::Fallback => "空白時的值（選填）",
        PaletteFormulaWord::TextValue => "文字列",
        PaletteFormulaWord::Characters => "字元數（選填）",
        PaletteFormulaWord::WithTax => "含稅 · {0}",
        PaletteFormulaWord::Multiply => "乘以比率 · {0}",
        PaletteFormulaWord::JoinColumns => "串接兩欄 · {0}",
        PaletteFormulaWord::Complete => "按 Tab 插入 · {0}",
        PaletteFormulaWord::RewriteHint => "Enter 重寫此欄 · Tab：改為在右側新增欄",
        PaletteFormulaWord::BesideHint => "Enter 在右側新增欄 · Tab：改為重寫此欄",
        PaletteFormulaWord::Field => "公式（例如 含稅 = ROUNDDOWN([單價]*110%, 0)）",
        PaletteFormulaWord::Hint => "Enter 在右側新增一欄 · 空儲存格不當作 0（可用 NZ([欄])）",
        PaletteFormulaWord::Empty => "輸入後預覽可見列 · ↑ 歷史公式 · [欄]? 範本",
        PaletteFormulaWord::Name => "計算{0}",
        PaletteFormulaWord::At => "第 {0} 個字元：{1}",
        PaletteFormulaWord::Blank => "（結果為空：{0}）",
    }
}

/// 式が読めなかった理由。
const fn fault(word: FormulaFault) -> &'static str {
    match word {
        FormulaFault::Empty => "請輸入公式",
        FormulaFault::TooLong => "公式太長（最多 1,000 個字元）",
        FormulaFault::TooDeep => "括號或函式巢狀過深（最多 32 層）",
        FormulaFault::Unexpected => "此處不能有該字元，或公式不完整",
        FormulaFault::UnclosedText => "文字缺少結尾的 \"",
        FormulaFault::UnclosedColumn => "欄缺少結尾的 ]",
        FormulaFault::UnknownColumn => "沒有該名稱的欄（也可以寫 [#3] 依序號指定）",
        FormulaFault::AmbiguousColumn => "有多個同名的欄（請寫 [#3] 依序號指定）",
        FormulaFault::UnknownFunction => {
            "未知的函式（IF, AND, OR, NOT, ROUND, ROUNDDOWN, ROUNDUP, NZ, LEFT）"
        }
        FormulaFault::Arguments => "函式的引數個數不對",
        FormulaFault::BadNumber => "不是有效的數字",
        FormulaFault::Percent => "% 只能接在數字後面，例如 110%",
        FormulaFault::Power => "不支援 ^（乘方）",
        FormulaFault::Chain => "比較不能連寫（請使用 AND）",
        FormulaFault::Truth => "條件（TRUE/FALSE）不能當作數字或文字；條件的位置請寫比較",
        FormulaFault::Compare => "無法比較（文字與數字，或文字之間比大小）",
    }
}

/// 式の結果が空になる理由の呼び名。
const fn blank(word: FormulaBlank) -> &'static str {
    match word {
        FormulaBlank::Empty => "空儲存格",
        FormulaBlank::Unreadable => "無法讀作數字的值",
        FormulaBlank::DivideByZero => "除以零",
        FormulaBlank::Overflow => "位數溢位",
        FormulaBlank::Argument => "引數不符",
    }
}

/// 列の分割と結合の段の文。
const fn columns(word: PaletteColumnsWord) -> &'static str {
    match word {
        PaletteColumnsWord::SplitLiteral => "用來分割的分隔文字（例：- 或空格）",
        PaletteColumnsWord::SplitPattern => "分割位置的規則運算式（例：[-/年月]）",
        PaletteColumnsWord::SplitWidths => "用逗號列出字元數（例：3,5,2）",
        PaletteColumnsWord::Join => "合併時使用的分隔文字（可留空）",
        PaletteColumnsWord::SplitHint => "Enter 在右側加入欄（保留原欄）· Tab 切換分割方式：{0}",
        PaletteColumnsWord::JoinHint => "Enter 在右側加入一欄，內容為所選欄合併的結果（保留原欄）",
        PaletteColumnsWord::SplitEmpty => "輸入後，這裡會顯示可見列的分割結果",
        PaletteColumnsWord::JoinEmpty => "不輸入分隔文字則直接合併",
    }
}

/// 探す段と置換の段の文。
const fn find(word: PaletteFindWord) -> &'static str {
    match word {
        PaletteFindWord::MatchCase => "區分大小寫",
        PaletteFindWord::WholeCell => "整個儲存格",
        PaletteFindWord::Regex => "Regex",
        PaletteFindWord::MatchWidth => "區分全形半形",
        PaletteFindWord::MatchKana => "區分平/片假名",
        PaletteFindWord::FindLabel => "尋找",
        PaletteFindWord::ReplaceLabel => "取代為",
        PaletteFindWord::FindText => "要尋找的文字",
        PaletteFindWord::ReplaceText => "取代成的文字（留空則刪除符合處）",
        PaletteFindWord::BrokenRegex => "無法解析的規則運算式",
        PaletteFindWord::ReplaceScoped => "{0} · Enter 取代並到下一個 · Alt+A 全部",
        PaletteFindWord::ReplaceKeys => "Enter 取代並到下一個 · Alt+A 全部 · Tab 切換輸入欄",
    }
}

/// 欄の下の案内と、候補の所に出す 1 行。
const fn hint(word: PaletteHintWord) -> &'static str {
    match word {
        PaletteHintWord::Print => "列印",
        PaletteHintWord::TryTheme => "Enter 確定 · Esc 返回 · 試用中：{0}",
        PaletteHintWord::TryReopen => "Enter 重新開啟 · Esc 返回 · 試用中：{0}",
        PaletteHintWord::ExportTurn => "Enter 或 ← → 變更值 · 不會改動目前的檔案",
        PaletteHintWord::ExportChoose => "Enter 選擇匯出位置 · 不會改動目前的檔案",
        PaletteHintWord::RoundtripCells => "讀回時字元可能改變：{0} 個儲存格（日圓符號、上劃線等）",
        PaletteHintWord::GoToHelp => "請用數字輸入列號（同時選欄則 1200,3）",
        PaletteHintWord::GoToRow => "Enter 跳到第 {0} 列",
        PaletteHintWord::GoToCell => "Enter 跳到第 {0} 列 · 第 {1} 欄",
        PaletteHintWord::Overwrite => "此檔案已存在。再按一次 Enter 覆寫，Esc 取消",
        PaletteHintWord::SaveHere => "Enter 以此路徑另存（格式與編碼維持不變）",
        PaletteHintWord::ExportHere => "Enter 匯出（{0}）",
        PaletteHintWord::NoMatch => "沒有符合「{0}」的{1}",
        PaletteHintWord::Planned => "「{0}」功能尚未提供（預計在之後的版本加入）",
    }
}

/// 候補の行の名前・右の字・候補の呼び名。
const fn row(word: PaletteRowWord) -> &'static str {
    match word {
        PaletteRowWord::Command => "操作",
        PaletteRowWord::Key => "按鍵",
        PaletteRowWord::Line => "項目",
        PaletteRowWord::Kind => "種類",
        PaletteRowWord::Problem => "問題",
        PaletteRowWord::Language => "語言",
        PaletteRowWord::Candidate => "候選項目",
        PaletteRowWord::Light => "淺色",
        PaletteRowWord::Dark => "深色",
        PaletteRowWord::CurrentTheme => "目前配色 · {0}",
        PaletteRowWord::Count => "{0} 處",
        PaletteRowWord::InspectEncoding => "取消並開啟問題清單",
        PaletteRowWord::EnterToGo => "Enter 跳至",
        PaletteRowWord::Score => "{0}% · {1} 欄",
        PaletteRowWord::RoundtripSave => "確認字元可能改變並儲存",
        PaletteRowWord::RoundtripSaveStop => "取消儲存",
        PaletteRowWord::RoundtripExport => "確認字元可能改變並匯出",
        PaletteRowWord::RoundtripExportStop => "取消匯出",
        PaletteRowWord::Back => "返回",
    }
}

/// 読み方の候補の名前。
const fn reading(word: PaletteReadingWord) -> &'static str {
    match word {
        PaletteReadingWord::UnclosedToEnd => "把直到結尾的內容當作一個儲存格（預設，RFC 4180）",
        PaletteReadingWord::UnclosedLiteral => "把未閉合的引號當作文字讀取（其後正常分割）",
        PaletteReadingWord::NoHeader => "無標題",
        PaletteReadingWord::HeaderOne => "第 {0} 列為標題",
        PaletteReadingWord::HeaderRange => "第 {0}～{1} 列為標題",
        PaletteReadingWord::QuoteRfc => "引號內用 \"\" 表示引號（RFC 4180）",
        PaletteReadingWord::QuoteSingle => "用單引號（'）括住",
        PaletteReadingWord::QuoteOther => "用 {0} 括住，用 {0}{0} 表示 {0}",
        PaletteReadingWord::QuoteBackslash => "引號內用 \\ 跳脫",
        PaletteReadingWord::QuoteOtherBackslash => "用 {0} 括住，內部用 \\ 跳脫",
        PaletteReadingWord::NoQuoteBackslash => "無引號，用 \\ 跳脫",
        PaletteReadingWord::Plain => "不使用引號與跳脫",
        PaletteReadingWord::Dialect => "{0}、{1}",
        PaletteReadingWord::Current => "目前讀取方式",
    }
}

/// 読み方の面ごとの欄の案内・呼び名と、文字コードの注。
const fn aspect(word: PaletteAspectWord) -> &'static str {
    match word {
        PaletteAspectWord::NoteJis => "JIS X 0201/0208（無擴充）",
        PaletteAspectWord::FilterDelimiter => "用英文字母篩選，或輸入一個分隔符號（例：tab, #）",
        PaletteAspectWord::FilterEncoding => "用英文字母篩選（例：sjis, utf8）",
        PaletteAspectWord::FilterQuoting => "用英文字母篩選（例：single）",
        PaletteAspectWord::FilterHeader => "依列號篩選（例：2、2-3）",
        PaletteAspectWord::FilterUnclosed => "用英文字母篩選（例：literal）",
        PaletteAspectWord::Encoding => "編碼",
        PaletteAspectWord::Delimiter => "分隔符號",
        PaletteAspectWord::Quoting => "引號處理方式",
        PaletteAspectWord::HeaderRow => "標題列",
        PaletteAspectWord::UnclosedQuote => "未閉合引號的讀取方式",
        PaletteAspectWord::NoteUtf8 => "多數工具的標準",
        PaletteAspectWord::NoteUtf8Bom => "Excel 可開啟的 UTF-8",
        PaletteAspectWord::NoteShiftJis => "Windows、Excel 的日文",
        PaletteAspectWord::NoteEucJp => "舊式 Unix 的日文",
        PaletteAspectWord::NoteWindows1252 => "西歐語言的 Windows",
        PaletteAspectWord::NoteUtf16 => "Excel 的 Unicode 文字",
    }
}

/// 書き出しの段の文。
const fn export(word: PaletteExportWord) -> &'static str {
    match word {
        PaletteExportWord::Template => "依此順序在左側選取欄並開啟匯出設定",
        PaletteExportWord::TemplateRepeated => "第 {0} 項名稱重複",
        PaletteExportWord::TemplateAmbiguous => "第 {0} 項符合多欄",
        PaletteExportWord::TemplateMissing => "找不到第 {0} 項對應的欄",
        PaletteExportWord::SaveCount => "輸出 {0} 列   新增 {1}   刪除 {2}",
        PaletteExportWord::SaveOrder => "原始列順序已變更",
        PaletteExportWord::SaveSchema => "欄位結構已變更",
        PaletteExportWord::SaveCells => "變更 {0} 列（隱藏 {1} 列）  {2} 個儲存格",
        PaletteExportWord::SaveExamples => "原始列、欄  {0}",
        PaletteExportWord::SaveBreaks => "原始換行符號 {0}   新增列 {1}",
        PaletteExportWord::MatchScope => "所有列，含未儲存的編輯   左 / 右",
        PaletteExportWord::MatchEqual => "相同",
        PaletteExportWord::MatchChanged => "變更",
        PaletteExportWord::MatchLeft => "僅左側",
        PaletteExportWord::MatchRight => "僅右側",
        PaletteExportWord::MatchDuplicate => "重複 · 檢查候選列",
        PaletteExportWord::MatchMissing => "缺少鍵",
        PaletteExportWord::MatchLimit => "超出比較上限",
        PaletteExportWord::MatchHelp => "請開啟另一個表並按檔案順序指定欄號",
        PaletteExportWord::MatchTotal => "輸入列數",
        PaletteExportWord::MatchKeys => "↓ 異常   Ctrl+Shift+S CSV",
        PaletteExportWord::MatchJump => "↑↓ 異常   ← 左列   → 右列   Tab 欄",
        PaletteExportWord::MatchSave => "建立異常 CSV   Enter / Esc",
        PaletteExportWord::MatchSaved => "已匯出",
        PaletteExportWord::MatchFailed => "無法匯出。未變更現有檔案",
        PaletteExportWord::MatchAdded => "新增列",
        PaletteExportWord::MatchAbsent => "無儲存格",
        PaletteExportWord::TemplateWait => "請檢查標題、可見列及索引進度",
        PaletteExportWord::Tab => "Tab",
        PaletteExportWord::Semicolon => "分號",
        PaletteExportWord::Pipe => "直線",
        PaletteExportWord::Comma => "逗號",
        PaletteExportWord::AsNeeded => "僅在需要時",
        PaletteExportWord::AllCells => "所有儲存格",
        PaletteExportWord::Describe => "{0} · {1} · {2} · 引號 {3}",
        PaletteExportWord::Encoding => "編碼",
        PaletteExportWord::Delimiter => "分隔符號",
        PaletteExportWord::LineBreak => "換行",
        PaletteExportWord::Quotes => "引號",
        PaletteExportWord::Rows => "列",
        PaletteExportWord::AllRows => "全部 · 儲存順序",
        PaletteExportWord::Selection => "選取範圍",
        PaletteExportWord::SelectedColumns => "所選欄含標頭",
        PaletteExportWord::VisibleRows => "可見列 · 顯示順序",
        PaletteExportWord::Write => "以此格式匯出…",
    }
}

/// キーの一覧に出す、パレットに無い操作の名前。
const fn key(word: PaletteKeyWord) -> &'static str {
    match word {
        PaletteKeyWord::MoveCursor => "移動游標",
        PaletteKeyWord::ExtendSelection => "延伸選取範圍",
        PaletteKeyWord::Page => "移動一個畫面",
        PaletteKeyWord::RowEnds => "移到列的兩端",
        PaletteKeyWord::ExtendClick => "將選取範圍延伸到按一下的儲存格",
        PaletteKeyWord::AddRange => "加入不相鄰的範圍",
        PaletteKeyWord::Sideways => "水平捲動",
        PaletteKeyWord::WheelZoom => "變更文字大小",
        PaletteKeyWord::NextTheme => "試用下一個配色",
        PaletteKeyWord::PreviousTheme => "試用上一個配色",
        PaletteKeyWord::Palette => "開啟命令選擇區",
        PaletteKeyWord::Cancel => "取消或返回",
        PaletteKeyWord::EditCell => "從結尾繼續編輯儲存格（切換輸入與編輯）",
        PaletteKeyWord::SwitchTyping => "在儲存格與詳細資料窗格之間切換輸入位置",
        PaletteKeyWord::ClearCell => "清空儲存格",
        PaletteKeyWord::BreakLine => "在儲存格內換行",
        PaletteKeyWord::FillSelection => "寫入選取範圍內的所有儲存格",
        PaletteKeyWord::Advance => "確定並向右、左、上移動",
    }
}

/// 「このアプリについて」の行。
const fn about(word: PaletteAboutWord) -> &'static str {
    match word {
        PaletteAboutWord::License => "可自由使用，修改須註明出處",
        PaletteAboutWord::Distribution => "散布須免費，禁止販售",
        PaletteAboutWord::Warranty => "不提供任何擔保 · NeNe Ledger License 1.0",
        PaletteAboutWord::Notices => "全文見 LICENSE，元件的著作權聲明見 THIRD-PARTY-NOTICES.txt",
    }
}

/// 文字コードの問題の一覧の文。
const fn encoding(word: PaletteEncodingWord) -> &'static str {
    match word {
        PaletteEncodingWord::ScopeSave => "要儲存的已編輯儲存格",
        PaletteEncodingWord::ScopeExport => "要匯出的整個表格",
        PaletteEncodingWord::Counting => "檢查中 · 已檢查 {0} 個儲存格 · Esc 中止",
        PaletteEncodingWord::NoIssues => "未發現編碼問題",
        PaletteEncodingWord::PageSummary => "{0}–{1} / {2} 個儲存格 · 無法寫入 {3} · 字元會變 {4}",
        PaletteEncodingWord::IssueUnrepresentable => "第 {0} 列 · 第 {1} 欄 · 無法寫入「{2}」U+{3}",
        PaletteEncodingWord::IssueRoundtrip => "第 {0} 列 · 第 {1} 欄 · 字元會變「{2}」U+{3}",
        PaletteEncodingWord::FirstPage => "前往最前 100 項",
        PaletteEncodingWord::PreviousPage => "前往上 100 項",
        PaletteEncodingWord::NextPage => "前往下 100 項",
        PaletteEncodingWord::LastPage => "前往最後 100 項",
        PaletteEncodingWord::ContinueSave => "要繼續以 {0} 儲存嗎？（↑ ↓ · Enter 確定）",
        PaletteEncodingWord::ContinueExport => "要繼續以 {0} 匯出嗎？（↑ ↓ · Enter 確定）",
        PaletteEncodingWord::HiddenRow => "第 {1} 列、第 {2} 欄已隱藏 · {0}",
        PaletteEncodingWord::InHeader => "{0} · 標題 第 {1} 列、第 {2} 欄",
        PaletteEncodingWord::InTable => "{0} · 表格 第 {1} 列、第 {2} 欄",
    }
}

/// 文字コードの問題の字の、置き換えの候補の案内。
const fn repair(word: PaletteRepairWord) -> &'static str {
    match word {
        PaletteRepairWord::Readback => "取代候選「{0}」U+{1} · 讀回",
        PaletteRepairWord::Mapping => "取代候選「{0}」U+{1} · 對應差異",
        PaletteRepairWord::NoCandidate => "無取代候選",
        PaletteRepairWord::DifferentCharacter => "這是另一個字元。請確認意思是否相同",
        PaletteRepairWord::KeepWithUtf8 => "要保留原字元，請以 UTF-8 匯出為其他格式",
        PaletteRepairWord::ReceiverDiffers => "請注意，字元可能因接收端而不同",
        PaletteRepairWord::FirstOnly => "僅顯示第一個問題字元。修正後儲存前請再次檢查",
        PaletteRepairWord::CopyCandidate => "Ctrl+C 複製候選 · 編輯、尋找取代請先按 Esc",
        PaletteRepairWord::MoveOnly => "Enter 僅跳至該處。編輯、尋找取代請先按 Esc",
    }
}

/// 構造の問題の一覧の文。
const fn structure(word: PaletteStructureWord) -> &'static str {
    match word {
        PaletteStructureWord::Columns => "欄數與標題不同",
        PaletteStructureWord::UnclosedQuote => "引號未閉合",
        PaletteStructureWord::InvalidEncoding => "無法依編碼讀取的位元組",
        PaletteStructureWord::TrailingQuote => "閉合引號後面有文字",
        PaletteStructureWord::Unasked => "索引完成後將檢查結構",
        PaletteStructureWord::Counting => "正在檢查結構…",
        PaletteStructureWord::Stale => "檔案已在外部變更。請按 F5 重新載入",
        PaletteStructureWord::Failed => "無法檢查結構。請重新載入後再試",
        PaletteStructureWord::Edited => "有未儲存的變更。儲存後將重新檢查結構",
        PaletteStructureWord::PartialUnknown => "僅檢查了一部分 · 標題欄數不明，未比較",
        PaletteStructureWord::PartialUnknownSkipped => {
            "僅檢查了一部分 · 標題欄數不明，未比較 · 未讀 {0} 列"
        }
        PaletteStructureWord::PartialLong => "僅檢查了一部分 · 有 {0} 個長列未能完整讀取",
        PaletteStructureWord::NoProblems => "未發現結構問題",
        PaletteStructureWord::Keys => "Enter 跳到第一列 · F8 / Shift+F8 跳到同類的下一個 / 上一個",
    }
}

const fn vim_help(word: VimHelpWord) -> &'static str {
    match word {
        VimHelpWord::Search => "Vim  搜尋按鍵或操作",
        VimHelpWord::Practice => "初識 Vim · 用範例表練習",
        VimHelpWord::Toggle => "切換一般與 Vim",
        VimHelpWord::Move => "向左、下、上、右移動",
        VimHelpWord::Down => "向下兩列，先輸入次數",
        VimHelpWord::Top => "回到第一列",
        VimHelpWord::Bottom => "最後一列 / 指定列",
        VimHelpWord::Cell => "顯示順序第 5 列第 5 欄",
        VimHelpWord::Original => "原表第 5 列第 5 欄（含標題）",
        VimHelpWord::Address => "移至指定列或列範圍結尾",
        VimHelpWord::Relative => "下兩列 / 上一列 / 末列",
        VimHelpWord::Ends => "首欄 / 末欄",
        VimHelpWord::Nonblank => "首個 / 最後一個非空儲存格",
        VimHelpWord::Next => "下一個 / 上一個非空儲存格",
        VimHelpWord::Lines => "下列 / 上列第一個值",
        VimHelpWord::Screen => "畫面頂端、中央、底部",
        VimHelpWord::Scroll => "目前列置頂、置中、置底",
        VimHelpWord::Page => "向下 / 上半頁",
        VimHelpWord::Find => "向前 / 向後搜尋",
        VimHelpWord::Again => "下一個 / 反向 / 第三個",
        VimHelpWord::Exact => "完全符合目前值",
        VimHelpWord::Partial => "搜尋包含目前值的儲存格",
        VimHelpWord::Edit => "從開頭 / 結尾編輯",
        VimHelpWord::Escape => "確認編輯並回到一般模式",
        VimHelpWord::Replace => "開啟取代",
        VimHelpWord::One => "目前儲存格首個 A 換為 B",
        VimHelpWord::All => "全表 A 換為 B，確認數量",
        VimHelpWord::Undo => "復原 / 重做",
        VimHelpWord::Mark => "標記 / 回到儲存格",
        VimHelpWord::Jump => "上一次 / 下一次跳轉",
        VimHelpWord::Scan => "向右找 X / 停在 X 前",
        VimHelpWord::Blank => "上一 / 下一空白列",
        VimHelpWord::Labels => "依列與欄的標籤跳轉",
        VimHelpWord::Task => "在此輸入半形英文字元",
        VimHelpWord::Type => "按鍵",
        VimHelpWord::Retry => "按 Backspace 修正，或點此清空",
        VimHelpWord::Osaka => "尋找 Osaka",
        VimHelpWord::Nara => "將 Osaka 改為 Nara，下一步會復原",
        VimHelpWord::Restore => "復原為 Osaka",
        VimHelpWord::Done => "完成！原表未變更",
        VimHelpWord::Intro => "Vim 用字母鍵在儲存格之間移動",
        VimHelpWord::Mode => "按左下角 Vim 啟用，Basic 回到一般模式",
        VimHelpWord::Normal => "移動模式下字母鍵執行指令",
        VimHelpWord::Safe => "練習表 · 原表不會改變",
        VimHelpWord::Below => "從 Tokyo 下移到 Osaka",
        VimHelpWord::Above => "上移回到 Tokyo",
        VimHelpWord::Arrow => "跟方向鍵一樣，不必按 Enter",
        VimHelpWord::Twice => "先按 2 再按 j，下移兩列",
        VimHelpWord::First => "連按兩次小寫 g",
        VimHelpWord::Slash => "類似 Ctrl+F，在 / 後輸入要找的文字",
        VimHelpWord::Swap => ":s/原文/新文/ 取代目前儲存格的內容",
        VimHelpWord::Revert => "類似 Ctrl+Z，復原上次變更",
        VimHelpWord::Quiz => "複習 · 自己尋找 Kyoto",
        VimHelpWord::Reveal => "顯示提示",
        VimHelpWord::Demo => "點按示範",
        VimHelpWord::AgainLesson => "再練習一次",
        VimHelpWord::Back => "返回指南",
    }
}

const fn column_menu(word: ColumnMenuWord) -> &'static str {
    match word {
        ColumnMenuWord::EstimatedDistinct => "不同值（估計）",
        ColumnMenuWord::KeepFirst => "保留首列，顯示後續重複列",
        ColumnMenuWord::KeepLast => "保留末列，顯示之前的重複列",
        ColumnMenuWord::RecheckDuplicates => "編輯後請重新執行 :duplicates",
        ColumnMenuWord::ReplaceLimit => "超過 1 MiB，無法套用",
        ColumnMenuWord::ReplaceSkipped => "後續編輯中取代結果超過 1 MiB 的儲存格將略過此規則",
        ColumnMenuWord::UnreadDates => "無法辨識的日期保留原樣",
        ColumnMenuWord::TransformEffect => "也影響後續輸入 · 儲存時清除復原紀錄",
        ColumnMenuWord::TransformConfirm => "Enter 套用至整欄 · Esc 取消",
        ColumnMenuWord::TransformPreview => "預計變更 / 全部資料列（含隱藏列）· 未套用",
        ColumnMenuWord::Text => "文字",
        ColumnMenuWord::Number => "數值",
        ColumnMenuWord::Empty => "空白儲存格",
        ColumnMenuWord::Clear => "清除排序與篩選",
        ColumnMenuWord::Prompt => "輸入篩選值",
        ColumnMenuWord::Select => "選取值",
        ColumnMenuWord::Search => "搜尋值",
        ColumnMenuWord::SelectAll => "全選",
        ColumnMenuWord::Apply => "套用",
        ColumnMenuWord::Cancel => "取消",
        ColumnMenuWord::Contains => "包含",
        ColumnMenuWord::Equal => "完全符合",
        ColumnMenuWord::ClearColumn => "清除此欄篩選",
        ColumnMenuWord::Blank | ColumnMenuWord::BlankRows => "空白",
        ColumnMenuWord::Limit => "值太多或過長。請輸入條件",
        ColumnMenuWord::Scope => "全部列計數",
        ColumnMenuWord::Summary => "欄摘要",
        ColumnMenuWord::Visible => "可見列",
        ColumnMenuWord::All => "所有列",
        ColumnMenuWord::DeleteFiltered => "刪除篩選列 · 按 Enter 查看列數",
        ColumnMenuWord::DeleteCount => "刪除可見的 {0} 列？輸入 {0} 後按 Enter · Esc 取消",
        ColumnMenuWord::DeleteLimit => "請先篩選部分列（最多 {0} 列資料）",
        ColumnMenuWord::SaveVisible => "以原格式另存標題和可見列",
        ColumnMenuWord::SaveVisibleLimit => "請先篩選、排序或隱藏列 · 需 1 至 {0} 列可見資料",
        ColumnMenuWord::ColumnView => "設定此欄的預設比較方式 · 儲存格內容不變",
        ColumnMenuWord::ApplySort => "套用顯示順序 · Ctrl+Z 復原 · Ctrl+S 儲存",
        ColumnMenuWord::ApplySortLimit => "請先排序所有列（最多 {0} 列資料）",
        ColumnMenuWord::CompareSort => "比較排序方式",
        ColumnMenuWord::Date => "日期",
        ColumnMenuWord::UnreadableLast => "無法讀取的值排在最後",
        ColumnMenuWord::Nonempty => "非空儲存格",
        ColumnMenuWord::Singletons => "只出現一次的值",
        ColumnMenuWord::DuplicateRows => "重複列",
        ColumnMenuWord::Missing => "缺少",
        ColumnMenuWord::Distinct => "不同值",
        ColumnMenuWord::Repeated => "重複值",
        ColumnMenuWord::Length => "字元數",
        ColumnMenuWord::InvalidDates => "無效日期",
        ColumnMenuWord::AsNumbers => "以數字檢視",
        ColumnMenuWord::Minimum => "最小值",
        ColumnMenuWord::Top => "前5項 · 非空儲存格",
        ColumnMenuWord::Maximum => "最大值",
        ColumnMenuWord::SummaryLimit => "已達上限，無法統計重複項目和頻率",
    }
}

const fn validation(word: ValidationWord) -> &'static str {
    match word {
        ValidationWord::NameMissing => "沒有標題為「{0}」的欄",
        ValidationWord::NameAmbiguous => "有多個標題為「{0}」的欄",
        ValidationWord::Moved => "第 {0} 欄 → 第 {1} 欄",
        ValidationWord::CheckedAll => "已檢查 {0} 列 · 正常 {1}",
        ValidationWord::CheckedFiltered => "已檢查 {2} 列中的 {0} 列 · 正常 {1}",
        ValidationWord::Preset => "內建規則",
        ValidationWord::Verified => "檔案標示的核對日期",
        ValidationWord::Duplicate => "值重複",
        ValidationWord::HeaderExpected => "第 {0} 欄預期的標題",
        ValidationWord::HeaderActual => "目前標題",
        ValidationWord::OutsideCp932 => "CP932 無法表示 · U+{0}",
        ValidationWord::Emoji => "含有表情符號",
        ValidationWord::Unchecked => "尚未檢查",
        ValidationWord::NoCheckRow => "請選取檢查結果中的一列",
        ValidationWord::Review => "尚未套用 · Enter 檢查 · Esc 取消",
        ValidationWord::Saved => "檢查規則已儲存",
        ValidationWord::Exists => "請先移動現有檔案或重新命名",
        ValidationWord::NoRules => "請先執行 :check",
        ValidationWord::BadFile => "規則或欄號無效",
        ValidationWord::BadVersion => "不支援此規則檔案",
        ValidationWord::FileLimit => "規則檔案上限為 1 MiB",
        ValidationWord::ReadFailed => "無法讀取規則",
        ValidationWord::WriteFailed => "無法儲存規則",
        ValidationWord::Check => "檢查欄",
        ValidationWord::Required => "必填",
        ValidationWord::Digits => "3位半形數字",
        ValidationWord::Trim => "檢查首尾空格",
        ValidationWord::Combined => "必填、3位半形數字、無首尾空格",
        ValidationWord::Missing => "缺少必填欄",
        ValidationWord::Blank => "必填欄位為空",
        ValidationWord::Space => "首尾有空白",
        ValidationWord::Number => "含非半形數字",
        ValidationWord::Characters => "超過 {0} 個字元",
        ValidationWord::Width => "寬度超過 {0}（全形計 2）",
        ValidationWord::OutsideJis0201 => "超出 JIS X 0201 範圍 U+{0}",
        ValidationWord::Pattern => "不符合正規表示式",
        ValidationWord::NotListed => "不在允許的清單中",
        ValidationWord::UnreadableNumber => "無法辨識為數字",
        ValidationWord::UnreadableDate => "無法辨識為日期",
        ValidationWord::HalfKana => "含半形片假名",
        ValidationWord::CheckKana => "檢查半形片假名",
        ValidationWord::Length => "需要{0}位半形數字",
        ValidationWord::Corrected => "已更正",
        ValidationWord::Previous => "上次檢查",
        ValidationWord::Hidden => "隱藏",
    }
}

/// 検査の結果を 2 つのファイルに書き出す段の文（ADR 0053）。
const fn split(word: PaletteSplitWord) -> &'static str {
    match word {
        PaletteSplitWord::Confirm => "在原檔案所在資料夾寫入兩個檔案   Enter 寫入 / Esc 取消",
        PaletteSplitWord::Counts => "全部 {0} 列 = 範圍外 {1} + 正常 {2} + 需確認 {3}",
        PaletteSplitWord::OkFile => "正常的列 → {0}",
        PaletteSplitWord::ReviewFile => "需確認的列 → {0}",
        PaletteSplitWord::Done => "已寫入兩個檔案",
        PaletteSplitWord::NoCheck => "請先執行檢查（:check …）",
        PaletteSplitWord::NoFile => "此表尚無檔案。請先另存新檔",
        PaletteSplitWord::Exists => "{0} 已存在。未寫入任何內容",
        PaletteSplitWord::NoSpace => "可用空間不足。未寫入任何內容",
        PaletteSplitWord::Cancelled => "已取消。未寫入任何內容",
        PaletteSplitWord::Changed => "原始檔案在外部被變更。未寫入任何內容",
        PaletteSplitWord::Unwritable => "無法寫入。未寫入任何內容",
        PaletteSplitWord::Unrepresentable => "有些值無法以原編碼寫入。未寫入任何內容",
        PaletteSplitWord::Incomplete => "未完成：已建立 {0}，但未建立 {1}",
        PaletteSplitWord::Recounted => "件數已變更。未寫入任何內容。請確認新件數後按 Enter 寫入",
        PaletteSplitWord::Undecodable => "第 {0} 列有無法以此編碼讀取的位元組。未寫入任何內容",
        PaletteSplitWord::ConfirmRecord => "在原檔案所在資料夾寫入三個檔案   Enter 寫入 / Esc 取消",
        PaletteSplitWord::RecordFile => "執行記錄 → {0}",
        PaletteSplitWord::RecordRecipe => "記錄的步驟：{0}",
        PaletteSplitWord::RecordFormula => "記錄的公式：「{0}」= {1}",
        PaletteSplitWord::RecordConditions => "記錄的條件：{0}",
        PaletteSplitWord::RecordUnsaved => "原始檔案的 SHA-256 為已儲存的內容，不含未儲存的編輯",
        PaletteSplitWord::DoneRecord => "已寫入三個檔案",
        PaletteSplitWord::ListJoin => "{0}、{1}",
    }
}

/// 書き出しの段の集計の文。
const fn sum(word: PaletteSumWord) -> &'static str {
    match word {
        PaletteSumWord::Line => "{0} [{1}]  {2}",
        PaletteSumWord::LineBare => "{0}  {1}",
        PaletteSumWord::UnitMarked => "{0} {1}",
        PaletteSumWord::NoUnit => "無單位",
        PaletteSumWord::Passed => "正常 {0}（{1} 列）",
        PaletteSumWord::PassedExcluded => "正常 {0}（{1} 列・排除 {2}）",
        PaletteSumWord::Flagged => "待確認 {0}（{1} 列）",
        PaletteSumWord::FlaggedExcluded => "待確認 {0}（{1} 列・排除 {2}）",
        PaletteSumWord::Both => "{0}· {1}",
        PaletteSumWord::Uncountable => "無法計算",
        PaletteSumWord::Syntax => "寫法：:check-split sum 4; sum 6 by 5; record（欄為 1…{0}）",
        PaletteSumWord::NoColumn => {
            "沒有第 {0} 欄。欄為 1…{1}（:check-split sum 4; sum 6 by 5; record）"
        }
        PaletteSumWord::TooManyUnits => "{0} 的單位超過 20 種。請檢查 by 的欄。未寫入任何內容",
        PaletteSumWord::Rule => "{0} 的計算規則：{1}",
        PaletteSumWord::OkClass => "正常",
        PaletteSumWord::ReviewClass => "待確認",
        PaletteSumWord::Ruled => {
            "{0} {1}（使用 {2} 列・其中零 {3}・排除：空白 {4}・無法測定 {5}・非數字 {6}）"
        }
        PaletteSumWord::RuledZeroed => {
            "{0} {1}（使用 {2} 列・其中零 {3}・其中空白視為 0 {4}・排除：無法測定 {5}・非數字 {6}）"
        }
        PaletteSumWord::Round => {
            "捨入須寫齊 round 位數 half|down|up each|total 三項（位數 -38…10）"
        }
        PaletteSumWord::Repeated => "{0} 在一個 sum 子句中只能寫一次",
        PaletteSumWord::Rate => {
            "換算須與 by 的欄一起寫成 rate 單位=比率,… to 單位。比率為大於 0 的十進位數"
        }
        PaletteSumWord::RepeatedUnit => "同一單位只能寫一次。to 的單位比率為 1，不寫在 rate 中",
        PaletteSumWord::Name => {
            "名稱中不能使用 ; 和控制字元。含空格、逗號、= 或 \" 的名稱請用 \"…\" 括起來"
        }
        PaletteSumWord::SameSum => "欄 {0} 在沒有規則的情況下合計了兩次。只寫一次",
    }
}

/// 前の実行の記録と比べる段の文（ADR 0054 の決定 7）。
const fn compare(word: PaletteCompareWord) -> &'static str {
    match word {
        PaletteCompareWord::Same => "結果與之前相同",
        PaletteCompareWord::SourceChanged => "原始檔案已變更",
        PaletteCompareWord::CountsSame => "列數與合計相同",
        PaletteCompareWord::UnsavedNow => "差異可能來自目前表格中未儲存的編輯",
        PaletteCompareWord::UnsavedBefore => "差異可能來自產生記錄時未儲存的編輯",
        PaletteCompareWord::UnsavedBoth => "差異可能來自產生記錄時與現在都有的未儲存編輯",
        PaletteCompareWord::Unexplained => "相同的輸入與條件卻得到不同的結果",
        PaletteCompareWord::MadeDifferently => "之前與現在的步驟或公式不同，結果的差異可能由此造成",
        PaletteCompareWord::Versions => "應用程式版本：之前 {0} → 現在 {1}",
        PaletteCompareWord::OtherConditions => "依記錄中的條件比較，而非畫面上的檢查",
        PaletteCompareWord::Conditions => "記錄的條件：{0}",
        PaletteCompareWord::Totals => "記錄的合計指定：{0}",
        PaletteCompareWord::Change => "{0}: {1} → {2}",
        PaletteCompareWord::Unknown => "此版本不認識的項目 {0}: {1}",
        PaletteCompareWord::NoFile => "無法與未儲存成檔案的表格比較。請先另存新檔",
        PaletteCompareWord::NotRecord => "{0} 不是執行記錄。未比較",
        PaletteCompareWord::BadRow => "{0} 的第 {1} 列不是項目與值兩欄。未比較",
        PaletteCompareWord::MissingKey => "{0} 中沒有項目 {1}。未比較",
        PaletteCompareWord::RepeatedKey => "{0} 中項目 {1} 出現兩次。未比較",
        PaletteCompareWord::BadValue => "無法讀取 {0} 中項目 {1} 的值。未比較",
        PaletteCompareWord::Version => "{0} 的記錄格式版本為 {1}，此應用程式無法比較",
        PaletteCompareWord::Inapplicable => "記錄的條件或合計指定無法套用到目前的表格。未比較",
        PaletteCompareWord::TooLarge => "{0} 超過 1 MiB，未讀取。未比較",
        PaletteCompareWord::Unreadable => "無法讀取 {0}。未比較",
        PaletteCompareWord::Cancelled => "已取消比較",
        PaletteCompareWord::Changed => "原始檔案在外部被變更。未比較",
    }
}

/// 前の実行の記録と比べる段に出す、記録の項目の呼び名と値。
const fn run_item(word: PaletteRunItemWord) -> &'static str {
    match word {
        PaletteRunItemWord::RecipeName => "所套用步驟的名稱",
        PaletteRunItemWord::RecipeVersion => "所套用步驟的格式版本",
        PaletteRunItemWord::RecipeSha256 => "所套用步驟的 SHA-256",
        PaletteRunItemWord::RecipeChanged => "套用步驟後的變更",
        PaletteRunItemWord::Formula => "第 {0} 個公式欄「{1}」的公式",
        PaletteRunItemWord::SourceName => "原始檔案名稱",
        PaletteRunItemWord::SourceBytes => "原始檔案大小（位元組）",
        PaletteRunItemWord::Unsaved => "未儲存的編輯",
        PaletteRunItemWord::Conditions => "檢查條件",
        PaletteRunItemWord::Scope => "對象範圍",
        PaletteRunItemWord::Totals => "合計指定",
        PaletteRunItemWord::RowsTotal => "全部列",
        PaletteRunItemWord::RowsOutside => "範圍外的列",
        PaletteRunItemWord::RowsOk => "正常的列",
        PaletteRunItemWord::RowsReview => "待確認的列",
        PaletteRunItemWord::Fault => "{0} 的違規（{1}）",
        PaletteRunItemWord::Column => "第 {0} 欄「{1}」",
        PaletteRunItemWord::ColumnUnit => "{0} [{1}]",
        PaletteRunItemWord::SumTotal => "{0} {1}的合計",
        PaletteRunItemWord::SumRows => "{0} {1}的合計列數",
        PaletteRunItemWord::SumExcluded => "{0} {1}的排除列數",
        PaletteRunItemWord::ClassOk => "正常",
        PaletteRunItemWord::ClassReview => "待確認",
        PaletteRunItemWord::Yes => "有",
        PaletteRunItemWord::No => "無",
        PaletteRunItemWord::ScopeAll => "全部",
        PaletteRunItemWord::ScopeFiltered => "篩選後的列",
        PaletteRunItemWord::Absent => "（無）",
        PaletteRunItemWord::ReasonDigits => "位數",
        PaletteRunItemWord::ReasonCharacters => "字元數上限",
        PaletteRunItemWord::ReasonWidth => "寬度上限",
        PaletteRunItemWord::ReasonJis0201 => "JIS X 0201 以外的字",
        PaletteRunItemWord::ReasonCp932 => "CP932 無法表示的字",
        PaletteRunItemWord::SumZero => "{0} {1}的零值列數",
        PaletteRunItemWord::SumBlank => "{0} {1}的空白列數",
        PaletteRunItemWord::SumBlankZero => "{0} {1}的空白視為 0 的列數",
        PaletteRunItemWord::SumUnmeasured => "{0} {1}的無法測定列數",
        PaletteRunItemWord::SumUnreadable => "{0} {1}的非數字列數",
        PaletteRunItemWord::SumClause => "{0}（第 {1} 個 sum）",
    }
}

/// 版付きの手順（レシピ）を確かめ・当て・保存する段の文（ADR 0052）。
const fn procedure(word: PaletteProcedureWord) -> &'static str {
    match word {
        PaletteProcedureWord::LoadReady => {
            "已檢查步驟。表格尚未變更。再按一次 Enter 套用（Esc 停止）"
        }
        PaletteProcedureWord::ResetDisplay => "套用前會先清除目前的篩選、排序、隱藏列和欄順序",
        PaletteProcedureWord::SaveReady => {
            "將把以下步驟寫入新檔案。再按一次 Enter 寫入（Esc 停止）"
        }
        PaletteProcedureWord::Step => "步驟 {0}：{1}",
        PaletteProcedureWord::Column => "「{0}」→ 第 {1} 欄",
        PaletteProcedureWord::AddColumns => "為全部 {0} 列新增欄",
        PaletteProcedureWord::Counting => "正在計數…",
        PaletteProcedureWord::Shown => "顯示 {0} 列，排除 {1} 列（共 {2} 列）",
        PaletteProcedureWord::Checked => "檢查的 {0} 列中有 {1} 列待確認",
        PaletteProcedureWord::CountLater => "使用了公式欄，列數在套用時計數",
        PaletteProcedureWord::MatchLater => "與另一個表格核對，列數在套用時計數",
        PaletteProcedureWord::Output => "預定輸出：{0}",
        PaletteProcedureWord::NoOutput => "未寫入輸出步驟（此表格尚未匯出）",
        PaletteProcedureWord::Saved => "已儲存步驟",
        PaletteProcedureWord::Applied => "已套用步驟。按一次 Ctrl+Z 可復原公式欄",
        PaletteProcedureWord::OutputReady => "按 Enter 開始執行輸入框中的匯出命令",
        PaletteProcedureWord::Cancelled => "已停止。表格維持套用前的狀態",
        PaletteProcedureWord::Stopped => "在步驟 {0} 停止：{1}。表格維持套用前的狀態",
        PaletteProcedureWord::Changed => "表格在外部被變更",
        PaletteProcedureWord::Unapplied => "無法套用到表格",
    }
}

/// 手順を読まない・当てない理由（ADR 0052）。
const fn procedure_fault(word: PaletteProcedureFaultWord) -> &'static str {
    match word {
        PaletteProcedureFaultWord::NotProcedure => {
            "{0} 不是步驟檔案（開頭不是 NeNe Ledger procedure 1）"
        }
        PaletteProcedureFaultWord::Version => "{0} 是步驟版本 {1}，此應用程式無法讀取",
        PaletteProcedureFaultWord::Unknown => "無法讀取這段文字：{0}",
        PaletteProcedureFaultWord::Number => "欄須以標題名稱書寫，不能用編號：{0}",
        PaletteProcedureFaultWord::Missing => "沒有標題為「{0}」的欄",
        PaletteProcedureFaultWord::Ambiguous => "標題為「{0}」的欄有 2 個以上",
        PaletteProcedureFaultWord::Repeated => "這種步驟只能寫一次",
        PaletteProcedureFaultWord::NameTaken => "公式欄名稱「{0}」與既有標題相同",
        PaletteProcedureFaultWord::Formula => "無法讀取公式：{0}",
        PaletteProcedureFaultWord::NoHeader => "只能套用於標題列恰為 1 列的表格",
        PaletteProcedureFaultWord::NoOther => "未開啟要核對的另一個表格。請先並排開啟兩個表格",
        PaletteProcedureFaultWord::NeedsChecks => "寫入兩個檔案需要檢查步驟",
        PaletteProcedureFaultWord::ReadOnly => "無法在唯讀表格新增公式欄",
        PaletteProcedureFaultWord::Busy => "表格仍在準備或編輯中。請稍候再按 Enter",
        PaletteProcedureFaultWord::Empty => "{0} 中沒有步驟",
        PaletteProcedureFaultWord::NothingToSave => {
            "還沒有可儲存的步驟。請先執行檢查、篩選、排序、公式欄、核對或匯出中的任一項"
        }
        PaletteProcedureFaultWord::Extension => "步驟檔案名稱以 .nlrecipe 結尾",
        PaletteProcedureFaultWord::TooLarge => "{0} 超過 1 MiB，未讀取",
        PaletteProcedureFaultWord::Unreadable => "無法讀取 {0}",
        PaletteProcedureFaultWord::Exists => "{0} 已存在，未取代",
        PaletteProcedureFaultWord::Unwritable => "無法寫入 {0}",
        PaletteProcedureFaultWord::Unsupported => "畫面上的 {0} 無法寫成步驟。未儲存",
        PaletteProcedureFaultWord::FormulaRows => "無法新增公式欄。{0}",
        PaletteProcedureFaultWord::NoRowsLeft => "套用列條件後沒有剩下的列，因此無法套用欄的排列",
        PaletteProcedureFaultWord::OutputScope => {
            "匯出的列範圍 {0} 需要產生它的步驟（visible 需要檢查、篩選或排序，selection 需要欄的排列）"
        }
    }
}

/// 複数の列でまとめて集計する段の文（ADR 0055 の決定 2）。
const fn group(word: PaletteGroupWord) -> &'static str {
    match word {
        PaletteGroupWord::Syntax => {
            "寫法：:group by 2, 3 month; sum 5（分組欄 1～8 個，欄為 1…{0}，日期可寫 year|month|day）"
        }
        PaletteGroupWord::NoColumn => "沒有第 {0} 欄。欄為 1…{1}（:group by 2, 3 month; sum 5）",
        PaletteGroupWord::Scope => "範圍：{0} · 對象 {1} 列／全部 {2} 列 · {3} 組",
        PaletteGroupWord::ScopeAll => "全部列",
        PaletteGroupWord::ScopeShown => "顯示中的列（已篩選）",
        PaletteGroupWord::Export => "寫出到 {0}  ↵",
        PaletteGroupWord::Confirm => "將新建 {0}（{1} 組，{2} 列）。再按一次 Enter 寫出",
        PaletteGroupWord::Exists => "{0} 已存在。不會取代",
        PaletteGroupWord::Written => "已寫出 {0}（{1} 列）",
        PaletteGroupWord::Failed => "無法寫出 {0}。未建立任何檔案",
        PaletteGroupWord::Entry => "{0}  —  {1} 列  ↵",
        PaletteGroupWord::Blank => "（空白）",
        PaletteGroupWord::Missing => "（無儲存格）",
        PaletteGroupWord::Unreadable => "（無法讀作日期）",
        PaletteGroupWord::Sum => {
            "合計 {0} · 平均 {1}（使用 {2} 件，其中為零 {3} · 排除：空白 {4}，無法測定 {5}，無法讀作數字 {6}）"
        }
        PaletteGroupWord::SumZeroed => {
            "合計 {0} · 平均 {1}（使用 {2} 件，其中為零 {3}，空白視為 0 的 {4} · 排除：無法測定 {5}，無法讀作數字 {6}）"
        }
        PaletteGroupWord::NoAverage => "無",
        PaletteGroupWord::TooManyGroups => "分組超過 10,000 個。請減少分組欄或先篩選。未顯示結果",
        PaletteGroupWord::TooManyUnits => {
            "{0} 在一個組中的單位超過 20 種。請檢查 by 欄。未顯示結果"
        }
        PaletteGroupWord::Stale => "計數後表格已變更。這些件數不是目前表格的。按 Enter 重新計數",
        PaletteGroupWord::NoRows => "沒有要計數的列",
    }
}
