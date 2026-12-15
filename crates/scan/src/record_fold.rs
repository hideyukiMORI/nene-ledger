//! 範囲のレコードを 1 つずつ受け取る畳み込み。

use crate::window_record::WindowRecord;
use core::ops::ControlFlow;

/// 範囲のレコードを 1 つずつ受け取る畳み込み（裏の仕事 `RangeJob` に渡す）。何を数えるかは呼ぶ側が決める。
pub trait RecordFold: Send {
    /// `RangeJob` で走査が成功したときだけ、結果を渡す前に同じ仕事で一度だけ仕上げる。
    fn finish_range(&mut self) {}

    /// レコードの番号 `number` の `record` を取り込む。範囲の先頭から順に、1 度ずつ呼ばれる。
    fn record(&mut self, number: u64, record: &WindowRecord);

    /// セル内でも中止を確認できる入口。中止は「見つかった」と区別して外側へ返す。
    fn record_checked<R: FnMut() -> ControlFlow<()>>(
        &mut self,
        number: u64,
        record: &WindowRecord,
        _report: R,
    ) -> ControlFlow<()> {
        self.record(number, record);
        ControlFlow::Continue(())
    }

    /// 全体が読めた短い行を、セル分割と所有コピーの前に除外できるか。
    /// 除外しても行番号・進捗には数える。長い行と構造検査はこの判定を通らず `record` に渡る。
    fn skips_record(&self, _number: u64, _bytes: &[u8]) -> bool {
        false
    }

    /// 長い行にも全体の構造要約が要るか。表示・通常検索の読み取り上限は変えない。
    fn inspects_structure(&self) -> bool {
        false
    }

    /// もう続きは要らないか（探し物を見つけた・ADR 0030 の決定 4）。`true` なら残りを読まずに終える（中止ではない）。
    fn is_done(&self) -> bool {
        false
    }
}
