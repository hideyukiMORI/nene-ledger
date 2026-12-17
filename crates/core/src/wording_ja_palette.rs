//! 文言の表: 日本語のパレット（見出し・欄の案内・段の文）（ADR 0011 の決定 2）。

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

/// 語 `word` の日本語の型紙。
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
        PaletteHeadingWord::Recent => "最近使った操作",
        PaletteHeadingWord::Frequent => "よく使う",
        PaletteHeadingWord::File => "ファイル",
        PaletteHeadingWord::Find => "探す・置き換える",
        PaletteHeadingWord::Edit => "編集",
        PaletteHeadingWord::RowsColumns => "行と列",
        PaletteHeadingWord::MoveSelect => "移動と選択",
        PaletteHeadingWord::Reading => "読み方・文字コード（文字化けしたとき）",
        PaletteHeadingWord::View => "表示",
        PaletteHeadingWord::Help => "ヘルプ",
        PaletteHeadingWord::Categories => "分類から選ぶ",
    }
}

/// 欄が空のときの案内。
const fn field(word: PaletteFieldWord) -> &'static str {
    match word {
        PaletteFieldWord::Commands => "したいことを打って探す（例: 保存・置換・文字化け）",
        PaletteFieldWord::GoTo => "行の番号（例: 1200、列も選ぶなら 1200,3）",
        PaletteFieldWord::Find => "探す文字（Enter で次・Shift+Enter で前）",
        PaletteFieldWord::SavePath => "保存先のファイルの場所と名前（例: /srv/data/表.csv）",
        PaletteFieldWord::ExportPath => {
            "書き出す先のファイルの場所と名前（例: /srv/data/表-書き出し.csv）"
        }
        PaletteFieldWord::RoundtripSave => "保存を続けますか（↑ ↓ で選ぶ・Enter 確定）",
        PaletteFieldWord::RoundtripExport => "書き出しを続けますか（↑ ↓ で選ぶ・Enter 確定）",
        PaletteFieldWord::Export => "書き出す形式を選ぶ（↑ ↓ で行 · ← → で値）",
        PaletteFieldWord::Keys => "キーか操作の名前で絞る（例: ctrl, shift, コピー）",
        PaletteFieldWord::About => "このアプリについて（Esc で閉じる）",
        PaletteFieldWord::Problems => "問題の一覧（Enter で最初の行へ）",
        PaletteFieldWord::EncodingIssues => "文字コードの問題（Enter で移動・Esc でやめる）",
        PaletteFieldWord::Themes => "配色の名前を英字で（例: solarized）",
        PaletteFieldWord::Candidates => "英字で絞る（例: tab, comma）。上から確からしい順",
    }
}

/// 式で列を作る段の文。
const fn formula(word: PaletteFormulaWord) -> &'static str {
    match word {
        PaletteFormulaWord::Argument => "{0} · 第{1}引数 · {2}",
        PaletteFormulaWord::Condition => "条件",
        PaletteFormulaWord::WhenTrue => "真のときの値",
        PaletteFormulaWord::WhenFalse => "偽のときの値",
        PaletteFormulaWord::Number => "数値",
        PaletteFormulaWord::Digits => "丸める桁数",
        PaletteFormulaWord::Value => "値",
        PaletteFormulaWord::Fallback => "空のときの値（省略可）",
        PaletteFormulaWord::TextValue => "文字列",
        PaletteFormulaWord::Characters => "文字数（省略可）",
        PaletteFormulaWord::WithTax => "税込 · {0}",
        PaletteFormulaWord::Multiply => "掛け率 · {0}",
        PaletteFormulaWord::JoinColumns => "2 列をつなぐ · {0}",
        PaletteFormulaWord::Complete => "Tab で挿入 · {0}",
        PaletteFormulaWord::RewriteHint => "Enter でこの列を書き直す · Tab で右に新しい列",
        PaletteFormulaWord::BesideHint => "Enter で右に新しい列を足す · Tab でこの列を書き直す",
        PaletteFormulaWord::Field => "式（例: 税込 = ROUNDDOWN([単価]*110%, 0)）",
        PaletteFormulaWord::Hint => "Enter で右に列を足す · 空のセルは 0 にしない（NZ([列]) で 0）",
        PaletteFormulaWord::Empty => "入力すると見えている行をプレビュー · ↑ 履歴 · [列]? でひな形",
        PaletteFormulaWord::Name => "計算{0}",
        PaletteFormulaWord::At => "{0} 文字目: {1}",
        PaletteFormulaWord::Blank => "（結果は空: {0}）",
    }
}

/// 式が読めなかった理由。
const fn fault(word: FormulaFault) -> &'static str {
    match word {
        FormulaFault::Empty => "式を打ってください",
        FormulaFault::TooLong => "式が長すぎます（1,000 字まで）",
        FormulaFault::TooDeep => "括弧や関数の入れ子が深すぎます（32 段まで）",
        FormulaFault::Unexpected => "ここには置けない字か、式が途中で終わっています",
        FormulaFault::UnclosedText => "文字列の \" が閉じていません",
        FormulaFault::UnclosedColumn => "列の ] が閉じていません",
        FormulaFault::UnknownColumn => "その名前の列がありません（[#3] のように番号でも指せます）",
        FormulaFault::AmbiguousColumn => {
            "同じ名前の列が 2 つ以上あります（[#3] のように番号で指してください）"
        }
        FormulaFault::UnknownFunction => {
            "知らない関数です（IF, AND, OR, NOT, ROUND, ROUNDDOWN, ROUNDUP, NZ, LEFT）"
        }
        FormulaFault::Arguments => "関数の引数の数が合いません",
        FormulaFault::BadNumber => "数として読めません",
        FormulaFault::Percent => "% は 110% のように数の後ろにだけ付けられます",
        FormulaFault::Power => "^（累乗）は使えません",
        FormulaFault::Chain => "比較は続けて書けません（AND で分けてください）",
        FormulaFault::Truth => {
            "条件（TRUE / FALSE）は数や文字列として使えません。条件の場所には比較を置きます"
        }
        FormulaFault::Compare => "その組は比べられません（文字列と数・文字列どうしの大小）",
    }
}

/// 式の結果が空になる理由の呼び名。
const fn blank(word: FormulaBlank) -> &'static str {
    match word {
        FormulaBlank::Empty => "空のセル",
        FormulaBlank::Unreadable => "数として読めない値",
        FormulaBlank::DivideByZero => "0 で割った",
        FormulaBlank::Overflow => "桁あふれ",
        FormulaBlank::Argument => "引数が合わない",
    }
}

/// 列の分割と結合の段の文。
const fn columns(word: PaletteColumnsWord) -> &'static str {
    match word {
        PaletteColumnsWord::SplitLiteral => "分ける区切りの字（例: - や空白）",
        PaletteColumnsWord::SplitPattern => "分ける所の正規表現（例: [-/年月]）",
        PaletteColumnsWord::SplitWidths => "字の数をカンマで並べる（例: 3,5,2）",
        PaletteColumnsWord::Join => "つなぐ区切りの字（空のままでもよい）",
        PaletteColumnsWord::SplitHint => "Enter で右に列を足す（元の列は残る）· Tab で分け方: {0}",
        PaletteColumnsWord::JoinHint => {
            "Enter で、選んだ列をつないだ 1 列を右に足す（元の列は残る）"
        }
        PaletteColumnsWord::SplitEmpty => "打つと、見えている行の分け方をここに見せます",
        PaletteColumnsWord::JoinEmpty => "区切りを打たなければ、そのままつなぎます",
    }
}

/// 探す段と置換の段の文。
const fn find(word: PaletteFindWord) -> &'static str {
    match word {
        PaletteFindWord::MatchCase => "大小を区別",
        PaletteFindWord::WholeCell => "セル全体",
        PaletteFindWord::Regex => "正規表現",
        PaletteFindWord::MatchWidth => "全角半角を区別",
        PaletteFindWord::MatchKana => "ひら/カタを区別",
        PaletteFindWord::FindLabel => "探す",
        PaletteFindWord::ReplaceLabel => "置き換え後",
        PaletteFindWord::FindText => "探す文字",
        PaletteFindWord::ReplaceText => "置き換える文字（空なら当たった所を消す）",
        PaletteFindWord::BrokenRegex => "読めない正規表現",
        PaletteFindWord::ReplaceScoped => "{0} · Enter 置き換えて次へ · Alt+A 全部",
        PaletteFindWord::ReplaceKeys => "Enter 置き換えて次へ · Alt+A 全部 · Tab 欄を替える",
    }
}

/// 欄の下の案内と、候補の所に出す 1 行。
const fn hint(word: PaletteHintWord) -> &'static str {
    match word {
        PaletteHintWord::Print => "印刷",
        PaletteHintWord::TryTheme => "Enter で決める · Esc で戻す · 試し中: {0}",
        PaletteHintWord::TryReopen => "Enter で開き直す · Esc で戻す · 試し中: {0}",
        PaletteHintWord::ExportTurn => "Enter か ← → で値を替える · 今のファイルは変えません",
        PaletteHintWord::ExportChoose => "Enter で書き出す先を選ぶ · 今のファイルは変えません",
        PaletteHintWord::RoundtripCells => {
            "保存して開き直すと字が変わるかもしれません: {0} セル（円記号・上線など）"
        }
        PaletteHintWord::GoToHelp => "数字で行の番号を（列も選ぶなら 1200,3）",
        PaletteHintWord::GoToRow => "Enter で {0} 行目へ",
        PaletteHintWord::GoToCell => "Enter で {0} 行目 · {1} 列目へ",
        PaletteHintWord::Overwrite => {
            "このファイルは既にあります。もう一度 Enter で上書き・Esc でやめる"
        }
        PaletteHintWord::SaveHere => {
            "Enter で、この場所と名前で保存する（区切りと文字コードは今のまま）"
        }
        PaletteHintWord::ExportHere => "Enter で書き出す（{0}）",
        PaletteHintWord::NoMatch => "「{0}」に合う{1}はありません",
        PaletteHintWord::Planned => "「{0}」はまだありません（今後の版で足す予定です）",
    }
}

/// 候補の行の名前・右の字・候補の呼び名。
const fn row(word: PaletteRowWord) -> &'static str {
    match word {
        PaletteRowWord::Command => "操作",
        PaletteRowWord::Key => "キー",
        PaletteRowWord::Line => "行",
        PaletteRowWord::Kind => "種類",
        PaletteRowWord::Problem => "問題",
        PaletteRowWord::Language => "言語",
        PaletteRowWord::Candidate => "候補",
        PaletteRowWord::Light => "ライト",
        PaletteRowWord::Dark => "ダーク",
        PaletteRowWord::CurrentTheme => "今の配色 · {0}",
        PaletteRowWord::Count => "{0} 件",
        PaletteRowWord::InspectEncoding => "やめて問題の一覧を開く",
        PaletteRowWord::EnterToGo => "Enter で移動",
        PaletteRowWord::Score => "{0}% · {1} 列",
        PaletteRowWord::RoundtripSave => "字が変わる可能性を確認して保存する",
        PaletteRowWord::RoundtripSaveStop => "保存をやめる",
        PaletteRowWord::RoundtripExport => "字が変わる可能性を確認して書き出す",
        PaletteRowWord::RoundtripExportStop => "書き出しをやめる",
        PaletteRowWord::Back => "戻る",
    }
}

/// 読み方の候補の名前。
const fn reading(word: PaletteReadingWord) -> &'static str {
    match word {
        PaletteReadingWord::UnclosedToEnd => "終わりまでを 1 つのセルにする（既定・RFC 4180）",
        PaletteReadingWord::UnclosedLiteral => {
            "閉じていない引用符を文字として読む（その先はふつうに切る）"
        }
        PaletteReadingWord::NoHeader => "見出しなし",
        PaletteReadingWord::HeaderOne => "{0} 行目が見出し",
        PaletteReadingWord::HeaderRange => "{0}〜{1} 行目が見出し",
        PaletteReadingWord::QuoteRfc => "引用符の中の \"\" で引用符（RFC 4180）",
        PaletteReadingWord::QuoteSingle => "シングルクォート（'）で囲む",
        PaletteReadingWord::QuoteOther => "{0} で囲み、{0}{0} で {0} を書く",
        PaletteReadingWord::QuoteBackslash => "引用符の中の \\ で逃がす",
        PaletteReadingWord::QuoteOtherBackslash => "{0} で囲み、中は \\ で逃がす",
        PaletteReadingWord::NoQuoteBackslash => "引用符なし・\\ で逃がす",
        PaletteReadingWord::Plain => "引用符も \\ も特別に扱わない",
        PaletteReadingWord::Dialect => "{0}・{1}",
        PaletteReadingWord::Current => "今の読み方",
    }
}

/// 読み方の面ごとの欄の案内・呼び名と、文字コードの注。
const fn aspect(word: PaletteAspectWord) -> &'static str {
    match word {
        PaletteAspectWord::NoteJis => "JIS X 0201・0208（拡張なし）",
        PaletteAspectWord::FilterDelimiter => "英字で絞るか、区切りの字を 1 つ打つ（例: tab, #）",
        PaletteAspectWord::FilterEncoding => "英字で絞る（例: sjis, utf8）",
        PaletteAspectWord::FilterQuoting => "英字で絞る（例: single）",
        PaletteAspectWord::FilterHeader => "行の番号で絞る（例: 2・2-3）",
        PaletteAspectWord::FilterUnclosed => "英字で絞る（例: literal）",
        PaletteAspectWord::Encoding => "文字コード",
        PaletteAspectWord::Delimiter => "区切り",
        PaletteAspectWord::Quoting => "引用符の扱い",
        PaletteAspectWord::HeaderRow => "見出しの行",
        PaletteAspectWord::UnclosedQuote => "閉じていない引用符の読み方",
        PaletteAspectWord::NoteUtf8 => "多くのソフトの標準",
        PaletteAspectWord::NoteUtf8Bom => "Excel で開ける UTF-8",
        PaletteAspectWord::NoteShiftJis => "Windows・Excel の日本語",
        PaletteAspectWord::NoteEucJp => "古い Unix の日本語",
        PaletteAspectWord::NoteWindows1252 => "欧文の Windows",
        PaletteAspectWord::NoteUtf16 => "Excel の Unicode テキスト",
    }
}

/// 書き出しの段の文。
const fn export(word: PaletteExportWord) -> &'static str {
    match word {
        PaletteExportWord::Template => "列を左に並べて選択し、書き出し設定へ（表示のみ）",
        PaletteExportWord::TemplateRepeated => "指定 {0} が重複しています",
        PaletteExportWord::TemplateAmbiguous => "指定 {0} と同名の列が複数あります",
        PaletteExportWord::TemplateMissing => "指定 {0} の列がありません",
        PaletteExportWord::SaveCount => "出力 {0}行   追加 {1}   削除 {2}",
        PaletteExportWord::SaveOrder => "原本行の順序を変更",
        PaletteExportWord::SaveSchema => "列構成を変更",
        PaletteExportWord::SaveCells => "変更 {0}行（非表示 {1}行）  {2}セル",
        PaletteExportWord::SaveExamples => "原本の行・列  {0}",
        PaletteExportWord::SaveBreaks => "原本の改行 {0}   追加行 {1}",
        PaletteExportWord::MatchScope => "全行・未保存の編集を含む   左 / 右",
        PaletteExportWord::MatchEqual => "一致",
        PaletteExportWord::MatchChanged => "変更",
        PaletteExportWord::MatchLeft => "左のみ",
        PaletteExportWord::MatchRight => "右のみ",
        PaletteExportWord::MatchDuplicate => "重複・候補を確認",
        PaletteExportWord::MatchMissing => "キー欠損",
        PaletteExportWord::MatchLimit => "照合の上限を超えました",
        PaletteExportWord::MatchHelp => "別の表を開き、保存順の列番号を指定してください",
        PaletteExportWord::MatchTotal => "入力行数",
        PaletteExportWord::MatchKeys => "↓ 例外   Ctrl+Shift+S 例外CSV",
        PaletteExportWord::MatchJump => "↑↓ 例外   ← 左の行   → 右の行   Tab 列",
        PaletteExportWord::MatchSave => "例外CSVを新規作成   Enter / Esc",
        PaletteExportWord::MatchSaved => "出力完了",
        PaletteExportWord::MatchFailed => "出力できません。既存ファイルは変更しません",
        PaletteExportWord::MatchAdded => "追加行",
        PaletteExportWord::MatchAbsent => "セルなし",
        PaletteExportWord::TemplateWait => "見出し・表示行・索引の完了を確認してください",
        PaletteExportWord::Tab => "タブ",
        PaletteExportWord::Semicolon => "セミコロン",
        PaletteExportWord::Pipe => "縦棒",
        PaletteExportWord::Comma => "カンマ",
        PaletteExportWord::AsNeeded => "必要なときだけ",
        PaletteExportWord::AllCells => "すべてのセル",
        PaletteExportWord::Describe => "{0} · {1} · {2} · 引用符 {3}",
        PaletteExportWord::Encoding => "文字コード",
        PaletteExportWord::Delimiter => "区切り",
        PaletteExportWord::LineBreak => "改行",
        PaletteExportWord::Quotes => "引用符",
        PaletteExportWord::Rows => "対象",
        PaletteExportWord::AllRows => "全行・保存順",
        PaletteExportWord::Selection => "選択範囲",
        PaletteExportWord::SelectedColumns => "選択列・見出し含む",
        PaletteExportWord::VisibleRows => "表示行・表示順",
        PaletteExportWord::Write => "この形式で書き出す…",
    }
}

/// キーの一覧に出す、パレットに無い操作の名前。
const fn key(word: PaletteKeyWord) -> &'static str {
    match word {
        PaletteKeyWord::MoveCursor => "カーソルを動かす",
        PaletteKeyWord::ExtendSelection => "選択を広げる",
        PaletteKeyWord::Page => "1 画面ぶん動かす",
        PaletteKeyWord::RowEnds => "行の端へ移る",
        PaletteKeyWord::ExtendClick => "押したセルまで選択を広げる",
        PaletteKeyWord::AddRange => "離れた範囲を足す",
        PaletteKeyWord::Sideways => "横に動かす",
        PaletteKeyWord::WheelZoom => "文字の大きさを変える",
        PaletteKeyWord::NextTheme => "次の配色を試す",
        PaletteKeyWord::PreviousTheme => "前の配色を試す",
        PaletteKeyWord::Palette => "コマンドパレットを開く",
        PaletteKeyWord::Cancel => "やめる・元に戻す",
        PaletteKeyWord::EditCell => "セルを続きから直す（入力と編集を替える）",
        PaletteKeyWord::SwitchTyping => "字を打つ先をセルと詳細ペインで替える",
        PaletteKeyWord::ClearCell => "セルを空にする",
        PaletteKeyWord::BreakLine => "セルの中で改行する",
        PaletteKeyWord::FillSelection => "選んだ範囲のすべてのセルに書く",
        PaletteKeyWord::Advance => "確定して右・左・上へ動く",
    }
}

/// 「このアプリについて」の行。
const fn about(word: PaletteAboutWord) -> &'static str {
    match word {
        PaletteAboutWord::License => "使うのは自由・改変はクレジット必須",
        PaletteAboutWord::Distribution => "配布は無償・販売は禁止",
        PaletteAboutWord::Warranty => {
            "無保証（NeNe Ledger License 1.0・LicenseRef-NeNe-Ledger-1.0）"
        }
        PaletteAboutWord::Notices => "全文は LICENSE、部品の著作権表示は THIRD-PARTY-NOTICES.txt",
    }
}

/// 文字コードの問題の一覧の文。
const fn encoding(word: PaletteEncodingWord) -> &'static str {
    match word {
        PaletteEncodingWord::ScopeSave => "保存する編集セル",
        PaletteEncodingWord::ScopeExport => "書き出す表全体",
        PaletteEncodingWord::Counting => "検査しています · {0} セルを確認 · Esc でやめる",
        PaletteEncodingWord::NoIssues => "文字コードの問題は見つかりませんでした",
        PaletteEncodingWord::PageSummary => "{0}〜{1} / {2} セル · 書けない {3} · 字が変わる {4}",
        PaletteEncodingWord::IssueUnrepresentable => "{0} 行 · {1} 列 · 書けない「{2}」U+{3}",
        PaletteEncodingWord::IssueRoundtrip => "{0} 行 · {1} 列 · 字が変わる「{2}」U+{3}",
        PaletteEncodingWord::FirstPage => "最初の 100 件へ",
        PaletteEncodingWord::PreviousPage => "前の 100 件へ",
        PaletteEncodingWord::NextPage => "次の 100 件へ",
        PaletteEncodingWord::LastPage => "最後の 100 件へ",
        PaletteEncodingWord::ContinueSave => "{0}の保存を続けますか（↑ ↓ で選ぶ・Enter 確定）",
        PaletteEncodingWord::ContinueExport => {
            "{0}の書き出しを続けますか（↑ ↓ で選ぶ・Enter 確定）"
        }
        PaletteEncodingWord::HiddenRow => "{1} 行・{2} 列は非表示です · {0}",
        PaletteEncodingWord::InHeader => "{0} · 見出し {1} 行・{2} 列",
        PaletteEncodingWord::InTable => "{0} · 表 {1} 行・{2} 列",
    }
}

/// 文字コードの問題の字の、置き換えの候補の案内。
const fn repair(word: PaletteRepairWord) -> &'static str {
    match word {
        PaletteRepairWord::Readback => "置き換えの候補「{0}」U+{1} · 保存して開き直すと変わる字",
        PaletteRepairWord::Mapping => "置き換えの候補「{0}」U+{1} · 受け取る側で変わりうる字",
        PaletteRepairWord::NoCandidate => "置き換えの候補はありません",
        PaletteRepairWord::DifferentCharacter => "別の字です。同じ意味かは確かめてください",
        PaletteRepairWord::KeepWithUtf8 => {
            "元の字を保つには「形式を変えて書き出す」で UTF-8 を選んでください"
        }
        PaletteRepairWord::ReceiverDiffers => {
            "受け取る側のソフトによって、字が変わることがあります"
        }
        PaletteRepairWord::FirstOnly => "各セルの最初の問題だけを表示。保存の前にもう一度検査",
        PaletteRepairWord::CopyCandidate => {
            "Ctrl+C で候補をコピー · 編集と置き換えは Esc で閉じてから"
        }
        PaletteRepairWord::MoveOnly => "Enter は移動だけです。編集と置き換えは Esc で閉じてから",
    }
}

/// 構造の問題の一覧の文。
const fn structure(word: PaletteStructureWord) -> &'static str {
    match word {
        PaletteStructureWord::Columns => "列の数が見出しと違う",
        PaletteStructureWord::UnclosedQuote => "引用符が閉じていない",
        PaletteStructureWord::InvalidEncoding => "文字コードで読めないバイト",
        PaletteStructureWord::TrailingQuote => "閉じた引用符の後ろに文字がある",
        PaletteStructureWord::Unasked => "索引ができたら構造を検査します",
        PaletteStructureWord::Counting => "構造を検査しています…",
        PaletteStructureWord::Stale => "ファイルが外で変わりました。F5 で読み直してください",
        PaletteStructureWord::Failed => {
            "構造を検査できませんでした。F5 で読み直してから、もう一度試してください"
        }
        PaletteStructureWord::Edited => "変えた所があります。保存した後に構造を検査し直します",
        PaletteStructureWord::PartialUnknown => {
            "検査は一部だけです · 見出しの列の数が分からないので比べていません"
        }
        PaletteStructureWord::PartialUnknownSkipped => {
            "検査は一部だけです · 見出しの列の数が分からないので比べていません · まだ読んでいない {0} 行"
        }
        PaletteStructureWord::PartialLong => {
            "検査は一部だけです · 長い行 {0} 件は全体を読めていません"
        }
        PaletteStructureWord::NoProblems => "構造の問題は見つかりませんでした",
        PaletteStructureWord::Keys => "Enter で最初の行へ · F8 / Shift+F8 で同じ種類の次 / 前へ",
    }
}

const fn vim_help(word: VimHelpWord) -> &'static str {
    match word {
        VimHelpWord::Search => "Vim  キーや操作を検索",
        VimHelpWord::Practice => "はじめての Vim　見本の表で練習する",
        VimHelpWord::Toggle => "通常と Vim を切り替える",
        VimHelpWord::Move => "左・下・上・右に移動",
        VimHelpWord::Down => "2 行下へ。数字は移動回数",
        VimHelpWord::Top => "先頭行へ戻る",
        VimHelpWord::Bottom => "最終行 / 指定行へ",
        VimHelpWord::Cell => "表示順のデータ 5 行目・5 列目",
        VimHelpWord::Original => "見出しを含む元の 5 行目・5 列目",
        VimHelpWord::Address => "行へ移動。カンマは行範囲",
        VimHelpWord::Relative => "2 行下 / 1 行上 / 最終行",
        VimHelpWord::Ends => "先頭列 / 最終列",
        VimHelpWord::Nonblank => "最初 / 最後の空でないセル",
        VimHelpWord::Next => "次 / 前の空でないセル",
        VimHelpWord::Lines => "次行 / 前行の最初の値へ",
        VimHelpWord::Screen => "画面の上・中央・下へ",
        VimHelpWord::Scroll => "現在行を上・中央・下に寄せる",
        VimHelpWord::Page => "半画面下 / 上に送る",
        VimHelpWord::Find => "前方 / 後方に検索",
        VimHelpWord::Again => "次 / 逆方向 / 3 件先へ",
        VimHelpWord::Exact => "現在の値を完全一致で検索",
        VimHelpWord::Partial => "現在の値を部分一致で検索",
        VimHelpWord::Edit => "セルに入力する（先頭から / 末尾から）",
        VimHelpWord::Escape => "入力を確定して移動に戻る",
        VimHelpWord::Replace => "置換欄を開く",
        VimHelpWord::One => "現在のセルの最初の A を B に",
        VimHelpWord::All => "表全体の A を B に。件数を確認",
        VimHelpWord::Undo => "取り消し / やり直し",
        VimHelpWord::Mark => "印を付ける / 印のセルへ戻る",
        VimHelpWord::Jump => "ジャンプ履歴を戻る / 進む",
        VimHelpWord::Scan => "右の X を探す / 手前で止まる",
        VimHelpWord::Blank => "前 / 次の空行へ",
        VimHelpWord::Labels => "行と列の印を出して飛ぶ",
        VimHelpWord::Task => "ここに半角英数で入力（日本語入力はオフ）",
        VimHelpWord::Type => "押すキー",
        VimHelpWord::Retry => "Backspace で直すか、ここをクリックして消す",
        VimHelpWord::Osaka => "Osaka を探す",
        VimHelpWord::Nara => "Osaka を Nara に変更（次に取り消します）",
        VimHelpWord::Restore => "取り消して Osaka に戻す",
        VimHelpWord::Done => "練習完了！ 元の表は変わっていません",
        VimHelpWord::Intro => "Vim では文字キーでセルを移動できます",
        VimHelpWord::Mode => "左下の Vim で始め、Basic で通常に戻る",
        VimHelpWord::Normal => "移動や検索をする状態です。入力は i で開始",
        VimHelpWord::Safe => "練習用の表　元の表は変わりません",
        VimHelpWord::Below => "Tokyo から 1 つ下の Osaka へ移動",
        VimHelpWord::Above => "1 つ上の Tokyo へ戻る",
        VimHelpWord::Arrow => "矢印キーと同じです。Enter は押しません",
        VimHelpWord::Twice => "2 の次に j を押すと、下に 2 回進みます",
        VimHelpWord::First => "小文字の g を続けて 2 回押します",
        VimHelpWord::Slash => "Ctrl+F と同じ検索です。/ の後に探す語を入力",
        VimHelpWord::Swap => ":s/変更前/変更後/ で今のセルを書き換えます",
        VimHelpWord::Revert => "Ctrl+Z と同じように、直前の変更を取り消します",
        VimHelpWord::Quiz => "復習　自分で Kyoto を検索してみましょう",
        VimHelpWord::Reveal => "ヒントを表示する",
        VimHelpWord::Demo => "クリックで実演",
        VimHelpWord::AgainLesson => "もう一度練習する",
        VimHelpWord::Back => "ガイドに戻る",
    }
}

const fn column_menu(word: ColumnMenuWord) -> &'static str {
    match word {
        ColumnMenuWord::EstimatedDistinct => "種類（概算）",
        ColumnMenuWord::KeepFirst => "最初を残し、後の重複行を表示",
        ColumnMenuWord::KeepLast => "最後を残し、前の重複行を表示",
        ColumnMenuWord::RecheckDuplicates => "編集後は :duplicates を再実行してください",
        ColumnMenuWord::ReplaceLimit => "1 MiB 超過のため適用不可",
        ColumnMenuWord::ReplaceSkipped => "後の編集で置換結果が1 MiBを超えたセルは置換しません",
        ColumnMenuWord::UnreadDates => "読めない日付（変更なし）",
        ColumnMenuWord::TransformEffect => "後からの入力にも適用 · 保存すると履歴を消去",
        ColumnMenuWord::TransformConfirm => "Enter で列に適用 · Esc で中止",
        ColumnMenuWord::TransformPreview => "変換予定 / 全データ行（非表示を含む）· 未適用",
        ColumnMenuWord::Text => "文字順",
        ColumnMenuWord::Number => "数値順",
        ColumnMenuWord::Empty => "空欄のみ",
        ColumnMenuWord::Clear => "並べ替え・絞り込みを解除",
        ColumnMenuWord::Prompt => "絞り込む値を入力",
        ColumnMenuWord::Select => "値を選択",
        ColumnMenuWord::Search => "値を検索",
        ColumnMenuWord::SelectAll => "すべて選択",
        ColumnMenuWord::Apply => "適用",
        ColumnMenuWord::Cancel => "キャンセル",
        ColumnMenuWord::Contains => "含む",
        ColumnMenuWord::Equal => "完全一致",
        ColumnMenuWord::ClearColumn => "この列の絞り込みを解除",
        ColumnMenuWord::Blank | ColumnMenuWord::BlankRows => "空欄",
        ColumnMenuWord::Limit => "候補が多いか長すぎます。条件を入力",
        ColumnMenuWord::Scope => "全行の件数",
        ColumnMenuWord::Summary => "列の要約",
        ColumnMenuWord::Visible => "表示行",
        ColumnMenuWord::All => "全行",
        ColumnMenuWord::DeleteFiltered => "抽出行の削除 · Enter で件数を確認",
        ColumnMenuWord::DeleteCount => "表示中の {0} 行を削除 · {0} を入力して Enter · Esc で中止",
        ColumnMenuWord::DeleteLimit => "一部の行に絞り込んでください（本文 {0} 行まで）",
        ColumnMenuWord::SaveVisible => "見出しと表示行を元の形式で別ファイルに保存",
        ColumnMenuWord::SaveVisibleLimit => {
            "絞り込み・並べ替え・非表示後の本文 1～{0} 行が必要です"
        }
        ColumnMenuWord::ColumnView => "列の既定の比較方法を指定 · セルの文字は変わりません",
        ColumnMenuWord::ApplySort => "表示順を保存順に反映 · Ctrl+Z で戻す · Ctrl+S で保存",
        ColumnMenuWord::ApplySortLimit => "全行の並べ替えが必要です（本文 {0} 行まで）",
        ColumnMenuWord::CompareSort => "読み取り率を見て並べ替え",
        ColumnMenuWord::Date => "日付順",
        ColumnMenuWord::UnreadableLast => "読めない値は末尾",
        ColumnMenuWord::Nonempty => "空欄・欠落を除く",
        ColumnMenuWord::Singletons => "1回だけ現れる値",
        ColumnMenuWord::DuplicateRows => "重複行",
        ColumnMenuWord::Missing => "欠落",
        ColumnMenuWord::Distinct => "種類",
        ColumnMenuWord::Repeated => "重複の種類",
        ColumnMenuWord::Length => "文字数",
        ColumnMenuWord::InvalidDates => "日付として読めない値",
        ColumnMenuWord::AsNumbers => "数として見る",
        ColumnMenuWord::Minimum => "最小",
        ColumnMenuWord::Top => "上位5件 · 空欄と欠落を除く",
        ColumnMenuWord::Maximum => "最大",
        ColumnMenuWord::SummaryLimit => "集計上限のため重複・頻度は不明",
    }
}

const fn validation(word: ValidationWord) -> &'static str {
    match word {
        ValidationWord::NameMissing => "見出し「{0}」の列がありません",
        ValidationWord::NameAmbiguous => "見出し「{0}」の列が複数あります",
        ValidationWord::Moved => "列 {0} → 列 {1}",
        ValidationWord::CheckedAll => "{0} 行を検査 · 正常 {1}",
        ValidationWord::CheckedFiltered => "全 {2} 行のうち {0} 行を検査 · 正常 {1}",
        ValidationWord::Preset => "同梱規則",
        ValidationWord::Verified => "規則に記載の確認日",
        ValidationWord::Duplicate => "同じ値が複数の行にあります",
        ValidationWord::HeaderExpected => "列 {0} で必要な見出し",
        ValidationWord::HeaderActual => "現在の見出し",
        ValidationWord::OutsideCp932 => "CP932 で表せません U+{0}",
        ValidationWord::Emoji => "絵文字を含みます",
        ValidationWord::Unchecked => "未判定",
        ValidationWord::NoCheckRow => "検査結果の行を選んでください",
        ValidationWord::Review => "未適用 · Enter で検査 · Esc で取消",
        ValidationWord::Saved => "検査規則を保存しました",
        ValidationWord::Exists => "同名あり。既存ファイルを移すか改名してください",
        ValidationWord::NoRules => "先に :check で検査してください",
        ValidationWord::BadFile => "規則または列番号が不正です",
        ValidationWord::BadVersion => "未対応の規則ファイルです",
        ValidationWord::FileLimit => "規則ファイルの上限は 1 MiB です",
        ValidationWord::ReadFailed => "規則を読み込めません",
        ValidationWord::WriteFailed => "規則を保存できません",
        ValidationWord::Check => "列を検査",
        ValidationWord::Required => "必須",
        ValidationWord::Digits => "半角数字3桁",
        ValidationWord::Trim => "前後の空白を検査",
        ValidationWord::Combined => "必須・半角数字3桁・前後空白",
        ValidationWord::Missing => "必須列が欠落",
        ValidationWord::Blank => "必須欄が空",
        ValidationWord::Space => "前後に空白",
        ValidationWord::Number => "半角数字以外を含む",
        ValidationWord::Characters => "{0}文字を超過",
        ValidationWord::Width => "全角2で{0}を超過",
        ValidationWord::OutsideJis0201 => "JIS X 0201 外 U+{0}",
        ValidationWord::Pattern => "正規表現に一致しません",
        ValidationWord::NotListed => "選択肢にない値です",
        ValidationWord::UnreadableNumber => "数値として読めません",
        ValidationWord::UnreadableDate => "日付として読めません",
        ValidationWord::HalfKana => "半角カナを含む",
        ValidationWord::CheckKana => "半角カナを検査",
        ValidationWord::Length => "半角数字{0}桁が必要",
        ValidationWord::Corrected => "修正済み",
        ValidationWord::Previous => "前回の検査",
        ValidationWord::Hidden => "非表示",
    }
}

/// 検査の結果を 2 つのファイルに書き出す段の文（ADR 0053）。
const fn split(word: PaletteSplitWord) -> &'static str {
    match word {
        PaletteSplitWord::Confirm => {
            "元のファイルと同じフォルダに2つ書き出す   Enter 書く / Esc やめる"
        }
        PaletteSplitWord::Counts => "全体 {0} 行 = 対象外 {1} + 正常 {2} + 要確認 {3}",
        PaletteSplitWord::OkFile => "正常な行 → {0}",
        PaletteSplitWord::ReviewFile => "要確認の行 → {0}",
        PaletteSplitWord::Done => "2つのファイルを書き出しました",
        PaletteSplitWord::NoCheck => "先に検査を実行してください（:check …）",
        PaletteSplitWord::NoFile => {
            "ファイルに保存していない表は書き出せません。先に名前を付けて保存してください"
        }
        PaletteSplitWord::Exists => "{0} が既にあります。何も書いていません",
        PaletteSplitWord::NoSpace => "保存先の空きが足りません。何も書いていません",
        PaletteSplitWord::Cancelled => "やめました。何も書いていません",
        PaletteSplitWord::Changed => "原本が外で変わりました。何も書いていません",
        PaletteSplitWord::Unwritable => "書けませんでした。何も書いていません",
        PaletteSplitWord::Unrepresentable => {
            "元の文字コードで表せない値があります。何も書いていません"
        }
        PaletteSplitWord::Incomplete => "未完了: {0} はできましたが、{1} はできていません",
        PaletteSplitWord::Recounted => {
            "件数が変わりました。何も書いていません。新しい件数を確かめて Enter で書きます"
        }
        PaletteSplitWord::Undecodable => {
            "{0} 行目に文字コードで読めないバイトがあるため、何も書いていません"
        }
        PaletteSplitWord::ConfirmRecord => {
            "元のファイルと同じフォルダに3つ書き出す   Enter 書く / Esc やめる"
        }
        PaletteSplitWord::RecordFile => "実行の記録 → {0}",
        PaletteSplitWord::RecordRecipe => "記録する手順: {0}",
        PaletteSplitWord::RecordFormula => "記録する式: 「{0}」= {1}",
        PaletteSplitWord::RecordConditions => "記録する条件: {0}",
        PaletteSplitWord::RecordUnsaved => {
            "元のファイルの SHA-256 は保存した中身のもので、保存していない編集を含みません"
        }
        PaletteSplitWord::DoneRecord => "3つのファイルを書き出しました",
        PaletteSplitWord::ListJoin => "{0}、{1}",
    }
}

/// 書き出しの段の集計の文。
const fn sum(word: PaletteSumWord) -> &'static str {
    match word {
        PaletteSumWord::Line => "{0} [{1}]  {2}",
        PaletteSumWord::LineBare => "{0}  {1}",
        PaletteSumWord::UnitMarked => "{0} {1}",
        PaletteSumWord::NoUnit => "単位なし",
        PaletteSumWord::Passed => "正常 {0}（{1} 件）",
        PaletteSumWord::PassedExcluded => "正常 {0}（{1} 件・除外 {2}）",
        PaletteSumWord::Flagged => "要確認 {0}（{1} 件）",
        PaletteSumWord::FlaggedExcluded => "要確認 {0}（{1} 件・除外 {2}）",
        PaletteSumWord::Both => "{0}· {1}",
        PaletteSumWord::Uncountable => "計算できない",
        PaletteSumWord::Syntax => "書き方: :check-split sum 4; sum 6 by 5; record（列は 1…{0}）",
        PaletteSumWord::NoColumn => {
            "{0} 列目はありません。列は 1…{1}（:check-split sum 4; sum 6 by 5; record）"
        }
        PaletteSumWord::TooManyUnits => {
            "{0} の単位が 20 種類を超えました。by の列を確かめてください。何も書いていません"
        }
        PaletteSumWord::Rule => "{0} の計算の規則: {1}",
        PaletteSumWord::OkClass => "正常",
        PaletteSumWord::ReviewClass => "要確認",
        PaletteSumWord::Ruled => {
            "{0} {1}（使った {2} 件・うちゼロ {3}・除外: 空欄 {4}・測定不能 {5}・数と読めない {6}）"
        }
        PaletteSumWord::RuledZeroed => {
            "{0} {1}（使った {2} 件・うちゼロ {3}・うち空欄を 0 とみなした {4}・除外: 測定不能 {5}・数と読めない {6}）"
        }
        PaletteSumWord::Round => {
            "丸めは round 桁 half|down|up each|total の 3 つをすべて書きます（桁は -38…10）"
        }
        PaletteSumWord::Repeated => "{0} は 1 つの sum の節に 1 度だけ書けます",
        PaletteSumWord::Rate => {
            "換算は by の列と一緒に rate 単位=率,… to 単位 と書きます。率は 0 より大きい十進数です"
        }
        PaletteSumWord::RepeatedUnit => {
            "同じ単位は 1 度だけ書けます。to の単位の率は 1 なので rate には書きません"
        }
        PaletteSumWord::Name => {
            "名前に ; と制御文字は使えません。空白・カンマ・=・\" を含む名前は \"…\" で囲みます"
        }
        PaletteSumWord::SameSum => "列 {0} の規則の無い集計を 2 度書いています。1 度だけ書きます",
    }
}

/// 前の実行の記録と比べる段の文（ADR 0054 の決定 7）。
const fn compare(word: PaletteCompareWord) -> &'static str {
    match word {
        PaletteCompareWord::Same => "結果は前と同じです",
        PaletteCompareWord::SourceChanged => "元のファイルが変わっています",
        PaletteCompareWord::CountsSame => "件数と集計は同じです",
        PaletteCompareWord::UnsavedNow => "今の表の保存していない編集で違っているのかもしれません",
        PaletteCompareWord::UnsavedBefore => {
            "記録した時の保存していない編集で違っているのかもしれません"
        }
        PaletteCompareWord::UnsavedBoth => {
            "記録した時と今の、両方の保存していない編集で違っているのかもしれません"
        }
        PaletteCompareWord::Unexplained => "同じ入力と条件なのに結果が違います",
        PaletteCompareWord::MadeDifferently => "結果の作り方（手順か計算式）が前と違います",
        PaletteCompareWord::Versions => "アプリの版: 前 {0} → 今 {1}",
        PaletteCompareWord::OtherConditions => "画面の検査ではなく、記録の条件で比べました",
        PaletteCompareWord::Conditions => "記録の条件: {0}",
        PaletteCompareWord::Totals => "記録の集計の指定: {0}",
        PaletteCompareWord::Change => "{0}: {1} → {2}",
        PaletteCompareWord::Unknown => "この版の知らない項目 {0}: {1}",
        PaletteCompareWord::NoFile => {
            "ファイルに保存していない表とは比べられません。先に名前を付けて保存してください"
        }
        PaletteCompareWord::NotRecord => "{0} は実行の記録ではありません。比べていません",
        PaletteCompareWord::BadRow => {
            "{0} の {1} 行目が項目と値の 2 列になっていません。比べていません"
        }
        PaletteCompareWord::MissingKey => "{0} に項目 {1} がありません。比べていません",
        PaletteCompareWord::RepeatedKey => "{0} に項目 {1} が 2 度あります。比べていません",
        PaletteCompareWord::BadValue => "{0} の項目 {1} の値を読めません。比べていません",
        PaletteCompareWord::Version => "{0} は記録の形の版 {1} で、このアプリでは比べられません",
        PaletteCompareWord::Inapplicable => {
            "記録の条件か集計の指定を今の表に当てられません。比べていません"
        }
        PaletteCompareWord::TooLarge => "{0} は 1 MiB を超えるので読みません。比べていません",
        PaletteCompareWord::Unreadable => "{0} を読めませんでした。比べていません",
        PaletteCompareWord::Cancelled => "比べるのをやめました",
        PaletteCompareWord::Changed => "元のファイルが外で変わりました。比べていません",
    }
}

/// 前の実行の記録と比べる段に出す、記録の項目の呼び名と値。
const fn run_item(word: PaletteRunItemWord) -> &'static str {
    match word {
        PaletteRunItemWord::RecipeName => "当てた手順の名前",
        PaletteRunItemWord::RecipeVersion => "当てた手順の形の版",
        PaletteRunItemWord::RecipeSha256 => "当てた手順の SHA-256",
        PaletteRunItemWord::RecipeChanged => "手順を当てた後の変更",
        PaletteRunItemWord::Formula => "{0} 番目の式の列「{1}」の式",
        PaletteRunItemWord::SourceName => "元のファイルの名前",
        PaletteRunItemWord::SourceBytes => "元のファイルの大きさ（バイト）",
        PaletteRunItemWord::Unsaved => "保存していない編集",
        PaletteRunItemWord::Conditions => "検査の条件",
        PaletteRunItemWord::Scope => "対象の範囲",
        PaletteRunItemWord::Totals => "集計の指定",
        PaletteRunItemWord::RowsTotal => "全体の行",
        PaletteRunItemWord::RowsOutside => "対象外の行",
        PaletteRunItemWord::RowsOk => "正常な行",
        PaletteRunItemWord::RowsReview => "要確認の行",
        PaletteRunItemWord::Fault => "{0}の違反（{1}）",
        PaletteRunItemWord::Column => "{0} 列目「{1}」",
        PaletteRunItemWord::ColumnUnit => "{0} [{1}]",
        PaletteRunItemWord::SumTotal => "{0} {1}の合計",
        PaletteRunItemWord::SumRows => "{0} {1}の集計した件数",
        PaletteRunItemWord::SumExcluded => "{0} {1}の除外した件数",
        PaletteRunItemWord::ClassOk => "正常",
        PaletteRunItemWord::ClassReview => "要確認",
        PaletteRunItemWord::Yes => "あり",
        PaletteRunItemWord::No => "なし",
        PaletteRunItemWord::ScopeAll => "全部の行",
        PaletteRunItemWord::ScopeFiltered => "絞り込んだ中",
        PaletteRunItemWord::Absent => "（無し）",
        PaletteRunItemWord::ReasonDigits => "桁数",
        PaletteRunItemWord::ReasonCharacters => "文字数の上限",
        PaletteRunItemWord::ReasonWidth => "幅の上限",
        PaletteRunItemWord::ReasonJis0201 => "JIS X 0201 に無い字",
        PaletteRunItemWord::ReasonCp932 => "CP932 で表せない字",
        PaletteRunItemWord::SumZero => "{0} {1}のゼロの件数",
        PaletteRunItemWord::SumBlank => "{0} {1}の空欄の件数",
        PaletteRunItemWord::SumBlankZero => "{0} {1}の空欄を 0 とみなした件数",
        PaletteRunItemWord::SumUnmeasured => "{0} {1}の測定不能の件数",
        PaletteRunItemWord::SumUnreadable => "{0} {1}の数と読めない件数",
        PaletteRunItemWord::SumClause => "{0}（{1} 番目の sum）",
    }
}

/// 版付きの手順（レシピ）を確かめ・当て・保存する段の文（ADR 0052）。
const fn procedure(word: PaletteProcedureWord) -> &'static str {
    match word {
        PaletteProcedureWord::LoadReady => {
            "手順を確かめました。表はまだ変えていません。もう一度 Enter で当てます（Esc でやめる）"
        }
        PaletteProcedureWord::ResetDisplay => {
            "今の絞り込み・並べ替え・隠した行・列の順は、外してから当てます"
        }
        PaletteProcedureWord::SaveReady => {
            "次の手順を新しいファイルに書きます。もう一度 Enter で書きます（Esc でやめる）"
        }
        PaletteProcedureWord::Step => "段階 {0}: {1}",
        PaletteProcedureWord::Column => "「{0}」→ {1} 列目",
        PaletteProcedureWord::AddColumns => "全 {0} 行に列を足します",
        PaletteProcedureWord::Counting => "件数を数えています…",
        PaletteProcedureWord::Shown => "表示 {0} 行・除外 {1} 行（全 {2} 行）",
        PaletteProcedureWord::Checked => "検査 {0} 行のうち要確認 {1} 行",
        PaletteProcedureWord::CountLater => "式の列を使うので、件数は当てるときに数えます",
        PaletteProcedureWord::MatchLater => "隣の表と照合します。件数は当てるときに数えます",
        PaletteProcedureWord::Output => "出力の予定: {0}",
        PaletteProcedureWord::NoOutput => {
            "出力の段階は書いていません（この表でまだ書き出していません）"
        }
        PaletteProcedureWord::Saved => "手順を保存しました",
        PaletteProcedureWord::Applied => "手順を当てました。式の列は Ctrl+Z 1 回で戻せます",
        PaletteProcedureWord::OutputReady => "欄の書き出しの命令は Enter で始まります",
        PaletteProcedureWord::Cancelled => "やめました。表は当てる前のままです",
        PaletteProcedureWord::Stopped => "段階 {0} で止めました: {1}。表は当てる前のままです",
        PaletteProcedureWord::Changed => "表が外で変わりました",
        PaletteProcedureWord::Unapplied => "表に当てられませんでした",
    }
}

/// 手順を読まない・当てない理由（ADR 0052）。
const fn procedure_fault(word: PaletteProcedureFaultWord) -> &'static str {
    match word {
        PaletteProcedureFaultWord::NotProcedure => {
            "{0} は手順のファイルではありません（1 行目が NeNe Ledger procedure 1 ではありません）"
        }
        PaletteProcedureFaultWord::Version => "{0} は手順の版 {1} で、このアプリでは読めません",
        PaletteProcedureFaultWord::Unknown => "読めない行です: {0}",
        PaletteProcedureFaultWord::Number => "列は見出しの名前で書きます。番号では書けません: {0}",
        PaletteProcedureFaultWord::Missing => "見出し「{0}」の列がありません",
        PaletteProcedureFaultWord::Ambiguous => "見出し「{0}」の列が 2 つ以上あります",
        PaletteProcedureFaultWord::Repeated => "この種類の段階は 1 つしか書けません",
        PaletteProcedureFaultWord::NameTaken => "式の列の名前「{0}」は既にある見出しと同じです",
        PaletteProcedureFaultWord::Formula => "式を読めません: {0}",
        PaletteProcedureFaultWord::NoHeader => "見出しの行が 1 行の表にだけ当てられます",
        PaletteProcedureFaultWord::NoOther => {
            "照合する隣の表が開いていません。先に 2 つ並べて開いてください"
        }
        PaletteProcedureFaultWord::NeedsChecks => {
            "2 つのファイルへの書き出しには検査の段階が要ります"
        }
        PaletteProcedureFaultWord::ReadOnly => "読み取り専用の表には式の列を足せません",
        PaletteProcedureFaultWord::Busy => {
            "表が準備中か編集中です。少し待ってから Enter を押してください"
        }
        PaletteProcedureFaultWord::Empty => "{0} に段階がありません",
        PaletteProcedureFaultWord::NothingToSave => {
            "保存する手順がまだありません。検査・絞り込み・並べ替え・式の列・照合・書き出しのどれかをしてから保存します"
        }
        PaletteProcedureFaultWord::Extension => "手順のファイルの名前は .nlrecipe で終わります",
        PaletteProcedureFaultWord::TooLarge => "{0} は 1 MiB を超えるので読みません",
        PaletteProcedureFaultWord::Unreadable => "{0} を読めませんでした",
        PaletteProcedureFaultWord::Exists => "{0} は既にあります。置き換えません",
        PaletteProcedureFaultWord::Unwritable => "{0} に書けませんでした",
        PaletteProcedureFaultWord::Unsupported => "画面の {0} は手順に書けません。保存していません",
        PaletteProcedureFaultWord::FormulaRows => "式の列を足せません。{0}",
        PaletteProcedureFaultWord::NoRowsLeft => {
            "行の条件の後に残る行が無いので、列の並べ方を当てられません"
        }
        PaletteProcedureFaultWord::OutputScope => {
            "書き出す行の範囲 {0} には、手順に元になる段階が要ります（visible は検査・絞り込み・並べ替え、selection は列の並べ方）"
        }
    }
}

/// 複数の列でまとめて集計する段の文（ADR 0055 の決定 2）。
const fn group(word: PaletteGroupWord) -> &'static str {
    match word {
        PaletteGroupWord::Syntax => {
            "書き方: :group by 2, 3 month; sum 5（組の列は 1〜8 個・列は 1…{0}・日付は year|month|day）"
        }
        PaletteGroupWord::NoColumn => {
            "{0} 列目はありません。列は 1…{1}（:group by 2, 3 month; sum 5）"
        }
        PaletteGroupWord::Scope => "範囲: {0}・対象 {1} 行／全体 {2} 行・{3} 組",
        PaletteGroupWord::ScopeAll => "全行",
        PaletteGroupWord::ScopeShown => "表示中の行（絞り込み中）",
        PaletteGroupWord::Export => "{0} に書き出す  ↵",
        PaletteGroupWord::Confirm => {
            "{0} を新しく作ります（{1} 組・{2} 行）。もう 1 度 Enter で書きます"
        }
        PaletteGroupWord::Exists => "{0} はもうあります。置き換えません",
        PaletteGroupWord::Written => "{0} を書きました（{1} 行）",
        PaletteGroupWord::Failed => "{0} を書けませんでした。何も作っていません",
        PaletteGroupWord::Entry => "{0}  —  {1} 行  ↵",
        PaletteGroupWord::Blank => "（空欄）",
        PaletteGroupWord::Missing => "（セルなし）",
        PaletteGroupWord::Unreadable => "（日付と読めない）",
        PaletteGroupWord::Sum => {
            "合計 {0}・平均 {1}（使った {2} 件・うちゼロ {3}・除外: 空欄 {4}・測定不能 {5}・数と読めない {6}）"
        }
        PaletteGroupWord::SumZeroed => {
            "合計 {0}・平均 {1}（使った {2} 件・うちゼロ {3}・うち空欄を 0 とみなした {4}・除外: 測定不能 {5}・数と読めない {6}）"
        }
        PaletteGroupWord::NoAverage => "なし",
        PaletteGroupWord::TooManyGroups => {
            "組が 10,000 を超えました。組の列を減らすか、絞り込んでから数えてください。結果は出していません"
        }
        PaletteGroupWord::TooManyUnits => {
            "{0} の単位が 1 つの組で 20 種類を超えました。by の列を確かめてください。結果は出していません"
        }
        PaletteGroupWord::Stale => {
            "数えた後に表が変わりました。この件数は今の表のものではありません。Enter で数え直します"
        }
        PaletteGroupWord::NoRows => "対象の行がありません",
    }
}
