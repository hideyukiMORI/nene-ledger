//! 保存の直前まで原本の変化を見張る対象。

use std::path::PathBuf;

use nene_ledger_application::file_stamp::FileStamp;

/// 通常の保存は保存先の印で守り、別名の保存・書き出しは読む原本も守る。
pub(crate) enum SourceGuard {
    /// 保存先の印で確かめる、またはメモリだけの原本。
    Unwatched,
    /// パスが開いたときのままか（形式を変える書き出し）。
    Path(PathBuf, FileStamp),
    /// 開いたままの原本が変わっていないか（古い原本からの別名保存）。
    Retained(FileStamp),
}
