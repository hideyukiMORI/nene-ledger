//! 保存の失敗（ADR 0025 の決定 3）。

use std::io::ErrorKind;
use std::path::PathBuf;

use nene_ledger_application::replace_failure::ReplaceFailure;

/// 保存の失敗。🔴 どの失敗でも原本は書いていない。置き換えの失敗だけは一時ファイルが残っている。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveFailure {
    /// 書き換えた値に、原本の文字コードで表せない字がある（SAVE-04）。値をそのまま持つ。
    Unrepresentable(String),
    /// 書き出す表に、選んだ文字コードで表せない字のあるセルがある（書き始める前の検査・ADR 0036 の決定 5）。
    /// 何も書いていない（書き出す先を作っていない）。
    UnrepresentableCells {
        /// セルの数。
        count: u64,
        /// 最初のセルの、表の行の位置（0 始まり・前書きと見出しの行も数える）。
        row: u64,
        /// 最初のセルの、表の列の位置（0 始まり）。
        column: usize,
    },
    /// 往復で別の字になる可能性のあるセルがある。まだ書いておらず、利用者の確認が必要（JP-02）。
    RoundtripCells {
        /// セルの数。
        count: u64,
        /// 最初のセルの行（0始まり）。
        row: u64,
        /// 最初のセルの列（0始まり）。
        column: usize,
    },
    /// 書き出す先が、今開いているファイルと同じ（書き出しは必ず別のファイルへ・ADR 0036 の決定 2）。何も書いていない。
    SameAsSource,
    /// 原本の道筋を解けない・原本の情報を読めない。
    Target(ErrorKind),
    /// 開いた後に、原本が外から変えられた（FILE-01）。書いていない（書いた一時ファイルは消した）。
    /// 差分の行の番号の意味が変わるので、上書きは選ばせない（別名で保存・やめる）。
    ChangedOutside,
    /// 書く前の確かめで、置き換えられないと分かった（Windows の共有違反・権限・FILE-04）。何も書いていない。
    Blocked(ReplaceFailure),
    /// 書く前の確かめで、保存先のボリュームの空きが足りないと分かった（SAVE-02・GitHub Issue #515）。何も書いていない。
    NoSpace {
        /// 書く量の見積もり（原本の大きさ・バイト）。
        needed: u64,
        /// 今の利用者が使える空き（バイト）。
        free: u64,
    },
    /// 原本にハードリンクがある（リンクの数）。置き換えるとリンクが切れるので、利用者に選ばせる（施主の判断 2）。
    HardLinked(u64),
    /// 一時ファイルを作れない・書けない・同期できない（一時ファイルは消した）。
    Write(ErrorKind),
    /// 原本を読めない（一時ファイルは消した）。
    Read(ErrorKind),
    /// 原本が計画より短い。外から変えられた（一時ファイルは消した）。
    SourceShrank,
    /// 置き換えられなかった。一時ファイルは `temporary` に残っている（再試行・別名で保存・やめるを選ばせる）。
    Replace {
        /// 失敗の種類。
        failure: ReplaceFailure,
        /// 残っている一時ファイル。
        temporary: PathBuf,
    },
    /// 計画を作れなかった（理由の文・書いた一時ファイルは消した・GitHub Issue #130）。
    Unplannable(String),
    /// 利用者が保存をやめた（書いた一時ファイルは消した・原本はそのまま・SAVE-02）。
    Cancelled,
    /// 裏の保存のスレッドを作れない（何も書いていない）。
    Spawn(ErrorKind),
    /// 裏の保存のスレッドが止まった（書いた一時ファイルが残っていることがある）。
    Panicked,
}
