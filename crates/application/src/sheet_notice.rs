//! 式のファイルの知らせ（ADR 0046 の補足 3）。

use nene_ledger_core::formula_fault::FormulaFault;

/// 式を書き出す・読み込むときの知らせ。読めない行が 1 つでもあれば、列は 1 つも足さない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetNotice {
    /// 式を書き出そうとしたが、式で作った列が無い。
    NoFormulas,
    /// 式のファイルに式が 1 つも無い。
    Empty,
    /// 行（1 から数える）が「名前 = 式」の形でない。
    Form(usize),
    /// 行（1 から数える）の名前の列が既にある。
    Name(usize),
    /// 行（1 から数える）の式が、理由により読めない。
    Formula(usize, FormulaFault),
    /// 循環参照に含まれる式の行番号。
    Cycle(usize),
    /// 式のファイルから、右の端に列を足した（列の数）。
    Read(usize),
    /// 式を書き出した（式の数）。
    Written(usize),
    /// 式のファイルに書けなかった。
    Unwritable,
    /// 式のファイルが大きすぎて書き出せなかった。
    TooLarge,
    /// 式のファイルを読めなかった（無い・大きすぎる・UTF-8 でない）。
    Unreadable,
    /// 書き出す先が、開いている表のファイルそのもの（原本は保存の経路でしか書かない・ADR 0005）。
    Source,
}
