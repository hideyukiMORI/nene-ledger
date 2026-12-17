//! 版付きの手順（レシピ）の 1 つの段階（ADR 0052 の決定 4）。列はいつも見出しの名前で持ち、番号は持たない（決定 2）。

use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::group_part::GroupPart;

/// 集計の列の見出し・単位の列の見出し・計算の規則の語（`round 0 half each`・ADR 0055。規則が無ければ空）。
pub type NamedSum = (String, Option<String>, String);

/// 手順の段階。閉じた集合。規則の続き（`required`・`num > 0`・`date desc`）は打つ命令と同じ字で、頭の空白も含めて持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcedureStep {
    /// 名前の順に列を左へ集めて選ぶ（`:template`）。
    Template(Vec<String>),
    /// 検査の規則（見出しと規則の続き・`:check`）。
    Checks(Vec<(String, String)>),
    /// 絞り込み（見出しと条件の続き・`:filter`）。
    Filter(String, String),
    /// 並べ替え（見出しと並べ方の続き・`:sort`）。
    Sort(String, String),
    /// 式の列（列の名前と式・ADR 0046）。
    Formula(String, String),
    /// 隣の表との照合（操作中の表の見出しと隣の表の見出しの組。鍵の組と、比べる組・ADR 0050）。
    Match(Vec<(String, String)>, Vec<(String, String)>),
    /// 書き出しの形式の語（`csv utf-8 crlf as-needed all-rows`・ADR 0036）。
    Export(String),
    /// 正常と要確認の 2 つのファイル（集計の列と単位の列の見出しと計算の規則・実行の記録を付けるか・ADR 0053・0054）。
    Split(Vec<NamedSum>, bool),
    /// グループ集計（組の列の見出しと見方・集計の列・ADR 0055 の決定 2・#1467）。当て終えると欄に `:group by …` を入れる。
    Group(Vec<(String, GroupPart)>, Vec<NamedSum>),
}
