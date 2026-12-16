//! 合成ルートだけが受ける意図（窓・ファイル・裏の探しを起こす・表の状態は変えない・GitHub Issue #377）。

/// 合成ルートだけが受ける意図。表（`Document`）とパレットは受けずに通す。1 つにまとめて、意図の `match` の列を短く保つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RootCommand {
    /// 新しい表を新しい窓で開く（Ctrl+N・ADR 0028 の決定 1）。
    NewTable,
    /// ファイルを選んで新しい窓で開く（Ctrl+O・GitHub Issue #344）。
    OpenFile,
    /// 列の数が見出しと違う次の（`forward` でなければ前の）行へ（F8・Shift+F8・GitHub Issue #338・#377）。
    FindRagged {
        /// 次へ探すか。
        forward: bool,
    },
    /// 閉じなかった引用符のある行へ飛ぶ（パレット・ADR 0018 の決定 2・GitHub Issue #519）。
    GoToUnclosedQuote,
    /// 原本を同じ読み方のまま読み直す（F5・パレット・ADR 0039 の決定 2）。
    Reload,
    /// 選択がかかる行を読んで、すぐ下に同じ値の行を足す（パレット・GitHub Issue #486）。
    DuplicateRows,
    /// 表の全部の行を読んで、選んだ列のすぐ右に同じ値の列を足す（パレット・GitHub Issue #488）。
    DuplicateColumns,
    /// 式で作った列の名前と式を、選んだテキストのファイルに書き出す（パレット・ADR 0046 の補足 3）。
    ExportFormulas,
    /// 式のファイルを選んで読み、右の端に式の列を足す（パレット・ADR 0046 の補足 3）。
    ImportFormulas,
    /// 元の1レコードを詳細ペインで直す（ADR 0038）。
    EditRecord,
    /// カーソルの枠の動きを見せるかを切り替えて、設定に残す（パレット・ADR 0045）。
    ToggleFocusMotion,
    /// 全画面を切り替える（F11・WIN-10）。
    ToggleFullscreen,
    /// 表の分割とペインの操作（ADR 0050）。
    Pane(nene_ledger_core::pane_command::PaneCommand),
}
