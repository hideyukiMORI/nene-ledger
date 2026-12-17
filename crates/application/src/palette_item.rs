//! パレットの候補。

use nene_ledger_core::dialect_candidate::DialectCandidate;

use crate::about_line::AboutLine;
use crate::command_id::CommandId;
use crate::export_line::ExportLine;
use crate::key_guide::KeyGuide;
use crate::palette_heading::PaletteHeading;
use crate::reading_choice::ReadingChoice;

/// パレットの候補 1 つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteItem {
    /// 保存を取り消して文字コードの問題を検査する。
    InspectEncoding,
    /// 現在表の問題セルへ移る。
    EncodingIssue(crate::encoding_issue::EncodingIssue),
    /// 問題一覧のページを替える。
    EncodingPage(crate::encoding_page_request::EncodingPageRequest),
    /// 往復文字の警告への答え。trueなら続け、falseなら取り消す。
    RoundtripDecision(bool),
    /// 操作。
    Command(CommandId),
    /// 配色（組み込みの表の中の位置）。
    Theme(usize),
    /// 表示言語の希望（選択肢の中の位置・ADR 0011）。
    Language(usize),
    /// 読み方の候補（Issue #52）。
    Reading(ReadingChoice),
    /// パレットに無いキーの操作（キーの一覧の後半・読むだけ・Issue #63）。
    Key(KeyGuide),
    /// 判別の候補の方言（点数の順・Issue #3）。
    Candidate(DialectCandidate),
    /// 「このアプリについて」の行（読むだけ・ADR 0032）。
    About(AboutLine),
    /// 問題の種類と該当するレコードの数。
    Problem(nene_ledger_core::structure_problem::StructureProblem, u64),
    /// 書き出しの段の行（形式の面か、書き出す行・ADR 0036）。
    Export(ExportLine),
    /// 列の分割の見本の行（読むだけ・`CommandPalette::preview` の何番目か・ADR 0037 の決定 2）。
    Preview(usize),
    /// 何も打っていない操作の一覧の見出し（選べない・GitHub Issue #420）。
    Heading(PaletteHeading),
    /// 最初の画面の分類の行（選ぶとその分類の操作だけの段へ進む・右に件数と `›`・GitHub Issue #1448）。
    Section(PaletteHeading),
    /// 分類の段の最初の行（`‹ 戻る`・選ぶと最初の画面へ戻る・GitHub Issue #1448）。
    Back,
}
