//! 列の足し消しの知らせ（ADR 0027）。

use crate::formula_tally::FormulaTally;
use crate::sheet_notice::SheetNotice;

/// 列の足し消しの知らせ。数は列の数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnsNotice {
    /// 列を足した。
    Inserted(usize),
    /// 列を消した（Ctrl+Z で戻せる）。
    Removed(usize),
    /// 列の足し消しを戻した。
    Undone(usize),
    /// 列の足し消しをやり直した。
    Redone(usize),
    /// 表示の上で入れ替えた列が離れているので、足し消しできない（列の並びを元に戻してから）。
    Reordered,
    /// すべての列は消せない（1 列は残す）。
    KeepOne,
    /// 列をファイルの並びごと移した（見出しのドラッグ・GitHub Issue #490）。
    Moved(usize),
    /// 列を複製した（すぐ右に同じ値の列を足した・GitHub Issue #488）。
    Duplicated(usize),
    /// 列の複製は表の全部の行を読むので、索引を作り終えて行の数が分かってから。
    AwaitIndex,
    /// 計算列は索引の完成後に使える。
    FormulaAwaitIndex,
    /// 計算列は元の行の表示で使える。
    FormulaView,
    /// 式の対象が上限を超えた（{0} は見出し込みの行数、{1} は上限）。
    FormulaLimit(u64),
    /// 列を分けて、すぐ右に列を足した（足した列の数・元の列は残る・ADR 0037）。
    Split(usize),
    /// 列をつないで、すぐ右に 1 列を足した（つないだ列の数・元の列は残る・ADR 0037）。
    Joined(usize),
    /// 分けるのは 1 列だけ（列全体を 2 列以上選んでいる）。
    SplitNeedsOne,
    /// つなぐには、続いた 2 列以上を列全体で選ぶ。
    JoinNeedsTwo,
    /// その分け方では、どの行の値も分かれない（列を足していない）。
    NothingSplits,
    /// 打った分け方を読めない（空・切れない正規表現・数字でない幅）。段は開いたまま。
    UnreadableSplit,
    /// 式の結果を、すぐ右の新しい列に書いた（行の数の内訳・元の列は残る・ADR 0046）。
    Formula(FormulaTally),
    /// 式で作った列を、直した式の結果で書き直した（行の数の内訳・ADR 0046 の補足）。
    Reformula(FormulaTally),
    /// 打った式を読めない。段は開いたまま（位置と理由は段の見本の所に出ている）。
    UnreadableFormula,
    /// 式に付けた名前の列が既にある。段は開いたまま（ADR 0046 の補足 3）。
    FormulaNameTaken,
    /// 式のファイルの知らせ（ADR 0046 の補足 3）。
    Sheet(SheetNotice),
}
