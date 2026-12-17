//! 文言の表: 日本語の表・詳細ペイン・セルの編集（ADR 0011 の決定 2）。まとまりごとに 1 関数。

use crate::table_detail_word::TableDetailWord;
use crate::table_find_word::TableFindWord;
use crate::table_hint_word::TableHintWord;
use crate::table_mark_word::TableMarkWord;
use crate::table_record_word::TableRecordWord;
use crate::table_replace_word::TableReplaceWord;
use crate::table_start_word::TableStartWord;
use crate::table_word::TableWord;

/// 語 `word` の日本語の型紙。
pub(crate) const fn text(word: TableWord) -> &'static str {
    match word {
        TableWord::RowNumber => "{0} 行目",
        TableWord::ColumnNumber => "{0} 列目",
        TableWord::ListJoin => "{0}・{1}",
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
        TableHintWord::PaletteHint => "F1 · Ctrl+Shift+P で操作の一覧",
        TableHintWord::Entering => "入力中 · Enter 確定 · Esc やめる · F2 編集へ",
        TableHintWord::Editing => "編集中 · Enter 確定 · Esc やめる · F2 入力へ",
        TableHintWord::MenuLabel => "≡ 操作",
        TableHintWord::ReadOnly => "{0}（読み取り専用）",
        TableHintWord::MoveColumns => "離した所へ列を移します（Esc でやめる）",
        TableHintWord::MoveRows => "離した所へ行を移します（Esc でやめる）",
        TableHintWord::DragSize => "{0} 行 × {1} 列",
        TableHintWord::SaveThenClose => "保存してから閉じます…",
        TableHintWord::StructureProblems => "構造の問題 {0} 件（問題の一覧）",
        TableHintWord::StructureProblemsPartial => {
            "構造の問題 {0} 件 · 検査は一部だけ（問題の一覧）"
        }
        TableHintWord::Saving => "保存しています…（Esc でやめる）",
        TableHintWord::SavingPercent => "保存しています… {0}%（Esc でやめる）",
        TableHintWord::Exporting => "書き出しています…（Esc でやめる）",
        TableHintWord::ExportingPercent => "書き出しています… {0}%（Esc でやめる）",
        TableHintWord::CountingRows => "行の数を数えています",
        TableHintWord::RowRange => "1〜{0} 行",
        TableHintWord::GoToRange => "{0} · 1〜{1} 列",
        TableHintWord::RowsUpTo => "{0} 行までです（Enter で末尾の行へ）",
        TableHintWord::ColumnsUpTo => "{0} 列までです（Enter で右端の列へ）",
    }
}

/// 検索（範囲の名札・結果の知らせ・絞り込む条件）。
const fn find(word: TableFindWord) -> &'static str {
    match word {
        TableFindWord::ScopeColumns => "範囲: {0}",
        TableFindWord::ScopeRow => "範囲: {0} 行目 × {1}",
        TableFindWord::ScopeRows => "範囲: {0}〜{1} 行目 × {2}",
        TableFindWord::ColumnSpan => "{0}〜{1}（{2} 列）",
        TableFindWord::NotFound => "見つかりません",
        TableFindWord::Wrapped => "表の端から続けて見つけました",
        TableFindWord::Stopped => "探すのをやめました",
        TableFindWord::Failed => "ファイルを読めず、探すのをやめました",
        TableFindWord::NothingToRepeat => "続けて探すものがありません",
        TableFindWord::BrokenPattern => "正規表現の式を読めません",
        TableFindWord::HeaderProblem => "見出しの {0} 行目に問題があります",
        TableFindWord::EditedStructure => "変えた所があります。保存した後に検査し直します",
        TableFindWord::NoRagged => "列の数が違う行は見つかりませんでした",
        TableFindWord::NoShape => "見出しの列の数が分かりません",
        TableFindWord::NoUnclosedQuote => "閉じていない引用符はありません",
        TableFindWord::OptionCase => "大小を区別",
        TableFindWord::OptionWholeCell => "セル全体",
        TableFindWord::OptionRegex => "正規表現",
        TableFindWord::OptionWidth => "全角半角を区別",
        TableFindWord::OptionsOn => "{0}（オン: {1}）",
        TableFindWord::Finding => "探しています…（Esc でやめる）",
        TableFindWord::FindingPercent => "探しています… {0}%（Esc でやめる）",
    }
}

/// 全部の置換（欄の案内・状態の行・確かめの内訳）。
const fn replace(word: TableReplaceWord) -> &'static str {
    match word {
        TableReplaceWord::GuideReady => "{0} セルを置き換えます · Enter 置き換える · Esc やめる",
        TableReplaceWord::GuideCountingPercent => "置き換えるセルを数えています… {0}% · Esc やめる",
        TableReplaceWord::GuideCounting => "置き換えるセルを数えています… · Esc やめる",
        TableReplaceWord::GuideReplaced => "{0} セルを置き換えました · 表で Ctrl+Z で戻す",
        TableReplaceWord::NoMatchingCells => "当たるセルがありません",
        TableReplaceWord::TooMany => {
            "100 万セルを超えるので置き換えません（範囲や条件を狭めてください）"
        }
        TableReplaceWord::Changed => "数えている間に表が変わりました（もう一度 Alt+A）",
        TableReplaceWord::Stopped => "置き換えをやめました",
        TableReplaceWord::Failed => "ファイルを読めず、置き換えをやめました",
        TableReplaceWord::StatusReady => {
            "{0} セルを置き換えます{1}（Enter で置き換える・Esc でやめる）"
        }
        TableReplaceWord::StatusCountingPercent => {
            "置き換えるセルを数えています… {0}%（Esc でやめる）"
        }
        TableReplaceWord::StatusCounting => "置き換えるセルを数えています…（Esc でやめる）",
        TableReplaceWord::Variant => "表記の違う “{0}” などにも当たる {1} セル",
        TableReplaceWord::Erase => "置き換え後が空なので、当たった所を消します",
        TableReplaceWord::Whole => "“{0}”→“{1}” {2} セル",
        TableReplaceWord::WholeOthers => "“{0}”→“{1}” {2} セル · ほか {3} 通り",
        TableReplaceWord::Partial => "一部だけ変わる {0} セル: “{1}”→“{2}” など",
    }
}

/// 詳細ペイン（案内・断り書き・見出しの行の補助の情報）。
const fn detail(word: TableDetailWord) -> &'static str {
    match word {
        TableDetailWord::CloseHint => "Ctrl+Shift+U で閉じる",
        TableDetailWord::EditingHint => "編集中 · Enter 確定 · Alt+Enter 改行 · Esc やめる",
        TableDetailWord::OriginalRow => "元の行",
        TableDetailWord::OutOfView => "〈カーソルの行は見えている範囲の外〉",
        TableDetailWord::Missing => "〈この行にはこの列のセルが無い〉",
        TableDetailWord::NoVisibleRows => "〈表示対象の行がありません〉",
        TableDetailWord::NoRows => "〈表に行が無い（見出しの行だけ）〉",
        TableDetailWord::EmptyCell => "〈空のセル〉",
        TableDetailWord::MoreLines => "〈あと {0} 行〉",
        TableDetailWord::RowTooWide => {
            "{0}（{1} 列・見出しは {2} 列 · Ctrl+Shift+P「余計なセル」で消せます）"
        }
        TableDetailWord::RowWidthDiffers => "{0}（列の数が違う: {1} 列・見出しは {2} 列）",
        TableDetailWord::Characters => "{0} 文字",
        TableDetailWord::BytesIn => "{0} で {1} バイト",
        TableDetailWord::Unrepresentable => "{0} で表せない字「{1}」U+{2} あり",
        TableDetailWord::CheckWidth => "全角2換算 {0} 桁",
        TableDetailWord::CompactCounts => "{0}字 {1}B {2}桁",
        TableDetailWord::JsonPretty => "JSON（整形して表示）",
    }
}

/// 表の印（見えない字）の名前。
const fn mark(word: TableMarkWord) -> &'static str {
    match word {
        TableMarkWord::LineBreak => "改行",
        TableMarkWord::Tab => "タブ",
        TableMarkWord::IdeographicSpace => "全角の空白",
        TableMarkWord::NoBreakSpace => "改行しない空白",
        TableMarkWord::ZeroWidth => "幅の無い字",
        TableMarkWord::Control => "制御文字",
    }
}

/// 元の行の編集（分け直しの見え・知らせ）と切り詰めた行。
const fn record(word: TableRecordWord) -> &'static str {
    match word {
        TableRecordWord::PreviewOne => "この行は {0} セル",
        TableRecordWord::PreviewSplit => "{0} 行に分割 · {1} セル",
        TableRecordWord::PreviewExpected => "{0}（見出し {1} セル）",
        TableRecordWord::CellRange => "{0}〜{1}",
        TableRecordWord::ClosedOnSave => "保存時に末尾で閉じる（次の行は変わらない）",
        TableRecordWord::KeptAsText => "引用符は文字のまま保存（次の行は変わらない）",
        TableRecordWord::ClosedOnSaveLast => "保存時に末尾で閉じる",
        TableRecordWord::KeptAsTextLast => "引用符は文字のまま保存",
        TableRecordWord::PreviousRow => "前の行（{0} 行目）",
        TableRecordWord::NextRow => "次の行（{0} 行目）",
        TableRecordWord::FileLine => "{0}（ファイルの {1} 行目）",
        TableRecordWord::FileLines => "{0}（ファイルの {1}〜{2} 行目）",
        TableRecordWord::CutWithTotal => "1 MiB で切り詰め（行の全体 {0}）",
        TableRecordWord::CutUnknown => "1 MiB で切り詰め（行は 1 MiB を超える）",
        TableRecordWord::NoSource => {
            "足した行には元の文字列がありません。保存してから直してください"
        }
        TableRecordWord::NeedsSave => {
            "この行か列の並びに変更があります。保存してから元の行を直してください"
        }
        TableRecordWord::Unread => "元の行を読めませんでした",
        TableRecordWord::TooLong => {
            "長い行は全体を直せません。引用符が閉じていないときは「文字として読む」で開き直してください"
        }
        TableRecordWord::Malformed => {
            "読めないバイトがあります。文字コードを選び直してから直してください"
        }
        TableRecordWord::Applied => "元の行を切り分け直しました（{0} 行 · Ctrl+Z で戻す）",
    }
}

/// 引数なしの起動の入口。
const fn start(word: TableStartWord) -> &'static str {
    match word {
        TableStartWord::Heading => "どちらで始めますか",
        TableStartWord::NewTable => "新しい表を作る",
        TableStartWord::OpenFile => "ファイルを開く…",
        TableStartWord::Keys => "Tab 選択 · Enter 確定 · Esc 新しい表",
        TableStartWord::ArgumentHint => "ファイルは引数で指定して開けます",
    }
}
