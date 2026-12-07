//! 操作の名前の語（FR-034・ADR 0011 の決定 2）。パレットの操作の一覧に出す。区分ごとの `enum` に分けて持つ。

use crate::edit_command_word::EditCommandWord;
use crate::file_command_word::FileCommandWord;
use crate::find_command_word::FindCommandWord;
use crate::help_command_word::HelpCommandWord;
use crate::move_command_word::MoveCommandWord;
use crate::reading_command_word::ReadingCommandWord;
use crate::rows_columns_command_word::RowsColumnsCommandWord;
use crate::view_command_word::ViewCommandWord;

/// 操作の名前。閉じた集合（RS-002）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommandWord {
    /// 「ファイル」の区分。
    File(FileCommandWord),
    /// 「探す・置き換える」の区分。
    Find(FindCommandWord),
    /// 「編集」の区分。
    Edit(EditCommandWord),
    /// 「行と列」の区分。
    RowsColumns(RowsColumnsCommandWord),
    /// 「移動と選択」の区分。
    MoveSelect(MoveCommandWord),
    /// 「読み方・文字コード」の区分。
    Reading(ReadingCommandWord),
    /// 「表示」の区分。
    View(ViewCommandWord),
    /// 「ヘルプ」の区分。
    Help(HelpCommandWord),
}
