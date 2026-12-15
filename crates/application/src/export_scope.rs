//! 書き出しと符号検査で共有する対象（SAVE-06）。
/// 行と列の選び方。初期値は必ず全行。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportScope {
    /// 保存順の全行。
    All,
    /// 絞り込みと非表示を反映した表示順の全列。
    Visible,
    /// 連続した1範囲だけを表示順に。
    Selection,
}
