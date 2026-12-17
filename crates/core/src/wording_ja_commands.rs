//! 文言の表: 日本語の操作の名前（ADR 0011 の決定 2）。

use crate::command_word::CommandWord;
use crate::edit_command_word::EditCommandWord;
use crate::file_command_word::FileCommandWord;
use crate::find_command_word::FindCommandWord;
use crate::help_command_word::HelpCommandWord;
use crate::move_command_word::MoveCommandWord;
use crate::reading_command_word::ReadingCommandWord;
use crate::rows_columns_command_word::RowsColumnsCommandWord;
use crate::view_command_word::ViewCommandWord;

/// 操作の語 `word` の日本語の名前。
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
        FileCommandWord::OpenFile => "ファイルを開く…",
        FileCommandWord::Save => "変えた所を保存する",
        FileCommandWord::Reload => "ファイルを読み直す",
        FileCommandWord::SaveAs => "名前を付けて保存する",
        FileCommandWord::ExportAs => "形式を変えて書き出す…",
        FileCommandWord::NewTable => "新しい表を作る",
    }
}

/// 「探す・置き換える」の区分の操作の名前。
const fn find(word: FindCommandWord) -> &'static str {
    match word {
        FindCommandWord::Find => "探す（見えている値で）",
        FindCommandWord::FindNext => "次を探す",
        FindCommandWord::FindPrevious => "前を探す",
        FindCommandWord::Replace => "置き換える（探して）",
        FindCommandWord::NextRaggedRow => "次の問題の行へ",
        FindCommandWord::PreviousRaggedRow => "前の問題の行へ",
        FindCommandWord::EncodingIssues => "文字コードの問題の一覧…",
        FindCommandWord::Problems => "問題の一覧…",
        FindCommandWord::GoToUnclosedQuote => "閉じていない引用符の行へ飛ぶ",
    }
}

/// 「編集」の区分の操作の名前。
const fn edit(word: EditCommandWord) -> &'static str {
    match word {
        EditCommandWord::Undo => "元に戻す",
        EditCommandWord::Redo => "やり直す",
        EditCommandWord::Copy => "選んだ範囲をコピーする",
        EditCommandWord::Cut => "選んだ範囲を切り取る（貼るまで元は消さない）",
        EditCommandWord::ToggleReadOnly => "読み取り専用を切り替える",
    }
}

/// 「行と列」の区分の操作の名前。
const fn rows_columns(word: RowsColumnsCommandWord) -> &'static str {
    match word {
        RowsColumnsCommandWord::InsertRowsAbove => "上に行を足す",
        RowsColumnsCommandWord::InsertRowsBelow => "下に行を足す",
        RowsColumnsCommandWord::AppendRow => "末尾に行を足す",
        RowsColumnsCommandWord::DuplicateRows => "行を複製する（すぐ下に同じ値の行を足す）",
        RowsColumnsCommandWord::DuplicateColumns => "列を複製する（すぐ右に同じ値の列を足す）",
        RowsColumnsCommandWord::RenameColumn => "列の名前を変える（見出しをその場で直す）",
        RowsColumnsCommandWord::SplitColumn => "列を分割する…",
        RowsColumnsCommandWord::JoinColumns => "列を結合する…",
        RowsColumnsCommandWord::FormulaColumn => "式で列を作る…",
        RowsColumnsCommandWord::ExportFormulas => "式を書き出す…",
        RowsColumnsCommandWord::ImportFormulas => "式を読み込む…",
        RowsColumnsCommandWord::RemoveRows => "行を消す",
        RowsColumnsCommandWord::InsertColumnsLeft => "左に列を足す",
        RowsColumnsCommandWord::InsertColumnsRight => "右に列を足す",
        RowsColumnsCommandWord::RemoveColumns => "列を消す",
        RowsColumnsCommandWord::EditRecord => "この行を元の文字のまま直す",
        RowsColumnsCommandWord::SplitCheckResult => "検査の結果を2つのファイルに書き出す…",
        RowsColumnsCommandWord::LoadRecipe => "手順を読み込んで当てる…",
        RowsColumnsCommandWord::SaveRecipe => "今の手順を保存する…",
        RowsColumnsCommandWord::GroupRows => "複数の列でまとめて集計する…",
        RowsColumnsCommandWord::CompareRunRecord => "前の実行の記録と比べる…",
        RowsColumnsCommandWord::TrimExtraCells => "この行の見出しより後ろのセルを消す",
        RowsColumnsCommandWord::MoveColumnsLeft => "選んだ列を左へ移す",
        RowsColumnsCommandWord::MoveColumnsRight => "選んだ列を右へ移す",
        RowsColumnsCommandWord::ResetColumns => "列の並びを元に戻す",
        RowsColumnsCommandWord::ResetWidths => "列の幅を元に戻す",
        RowsColumnsCommandWord::FreezeColumns => "カーソルの列まで左に固定する",
        RowsColumnsCommandWord::UnfreezeColumns => "列の固定を外す",
    }
}

/// 「移動と選択」の区分の操作の名前。
const fn moving(word: MoveCommandWord) -> &'static str {
    match word {
        MoveCommandWord::Top => "表の先頭に移る",
        MoveCommandWord::Bottom => "表の末尾に移る",
        MoveCommandWord::GoTo => "行へ飛ぶ…",
        MoveCommandWord::JumpByLabels => "印を出して飛ぶ",
        MoveCommandWord::SelectAll => "すべてのセルを選ぶ",
        MoveCommandWord::SelectRows => "行全体を選ぶ",
        MoveCommandWord::SelectColumns => "列全体を選ぶ",
    }
}

/// 「読み方・文字コード」の区分の操作の名前。
const fn reading(word: ReadingCommandWord) -> &'static str {
    match word {
        ReadingCommandWord::ChooseDialect => "判別の候補から選んで開き直す…",
        ReadingCommandWord::ChooseEncoding => "文字コードを選んで開き直す…",
        ReadingCommandWord::ChooseDelimiter => "区切りを選んで開き直す…",
        ReadingCommandWord::ChooseQuoting => "引用符の扱いを選んで開き直す…",
        ReadingCommandWord::ChooseUnclosedQuote => "閉じていない引用符の読み方を選んで開き直す…",
        ReadingCommandWord::ChooseHeader => "見出しの行を選ぶ…",
    }
}

/// 「表示」の区分の操作の名前。
const fn view(word: ViewCommandWord) -> &'static str {
    match word {
        ViewCommandWord::CloseDetail => "詳細ペインを閉じる",
        ViewCommandWord::OpenDetail => "詳細ペインを開く",
        ViewCommandWord::ZoomIn => "文字を大きくする",
        ViewCommandWord::ZoomOut => "文字を小さくする",
        ViewCommandWord::ZoomReset => "文字の大きさを戻す",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::SideBySide) => "左右に分割する",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Stacked) => "上下に分割する",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::OpenOther) => {
            "別のファイルを隣のペインで開く…"
        }
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Switch) => "隣のペインに移る",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::ToggleSync) => {
            "スクロールの同期を切り替える"
        }
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Close) => "このペインを閉じる",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Enlarge) => {
            "このペインを大きくする"
        }
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Shrink) => "このペインを小さくする",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Equalize) => {
            "ペインの大きさをそろえる"
        }
        ViewCommandWord::ToggleFullscreen => "全画面を切り替える",
        ViewCommandWord::ToggleFocusMotion => "カーソルの枠の動きを切り替える",
        ViewCommandWord::ChooseTheme => "配色を選ぶ…",
        ViewCommandWord::ChooseLanguage => "表示言語を選ぶ (Language)…",
    }
}

/// 「ヘルプ」の区分の操作の名前。
const fn help(word: HelpCommandWord) -> &'static str {
    match word {
        HelpCommandWord::VimHelp => "Vim 操作ガイド・練習…",
        HelpCommandWord::ShowKeys => "キーの一覧を見る…",
        HelpCommandWord::ShowAbout => "このアプリについて…",
    }
}
