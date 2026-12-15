//! ある範囲のレコードを、近い目印から切って返す。

use core::ops::ControlFlow;

use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::records::Records;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_core::unclosed_quote::UnclosedQuote;

use crate::block_size::BlockSize;
use crate::mark::Mark;
use crate::record_length::RecordLength;
use crate::record_range::RecordRange;
use crate::record_span::RecordSpan;
use crate::record_starts::RecordStarts;
use crate::record_visit::RecordVisit;
use crate::record_window::RecordWindow;
use crate::scan_failure::ScanFailure;
use crate::source::Source;
use crate::sparse_index::SparseIndex;
use crate::window_record::{RECORD_READ_LIMIT, WindowRecord};

/// `range` のレコードを、その前で最も近い目印から切って返す（ADR 0017 の決定 2）。
///
/// まず状態機械でレコードの境目（バイト位置）だけを探し、次に 1 レコードにつき `RECORD_READ_LIMIT` までを読む。
/// 記憶は求めた件数 × 上限で抑えられ、ファイルやレコードの大きさに比例しない（BIG-04）。
/// 作り終える前の索引でもよい。目印より先は、最後の目印から切り進める（BIG-02）。目印が無ければ BOM の後ろから。
///
/// # Errors
///
/// 読み出しの失敗。
pub fn read_records(
    source: &Source,
    index: &SparseIndex,
    format: TextFormat,
    range: RecordRange,
) -> Result<RecordWindow, ScanFailure> {
    read_records_after(source, index, format, (range, None))
}

/// [`read_records`] と同じ答えを、前に読んで始まりが分かっているレコード `known`（[`RecordWindow::last_mark`]）からも
/// 探して返す。`known` が `range` の最初のレコードより前で、索引の目印より近ければ、そこから境目を探す（番号の順に 1 行
/// ずつ引く保存の計画で、行ごとに目印から探し直すと目印の中で行の数の 2 乗の手間になった・GitHub Issue #209）。
///
/// # Errors
///
/// 読み出しの失敗。
pub fn read_records_after(
    source: &Source,
    index: &SparseIndex,
    format: TextFormat,
    (range, known): (RecordRange, Option<Mark>),
) -> Result<RecordWindow, ScanFailure> {
    let mark = starting_mark(source, (index, format), range, known)?;
    read_records_from(source, (index, format), mark, range)
}

/// 前の目印を使い、境界探索中にも中止を確認して読む。中止時の部分結果は返さない。
///
/// # Errors
///
/// 原本を読めなかった場合。
pub fn read_records_stoppable<P: Fn() -> bool>(
    source: &Source,
    (index, format): (&SparseIndex, TextFormat),
    (range, known): (RecordRange, Option<Mark>),
    stopped: P,
) -> Result<RecordWindow, ScanFailure> {
    collect_records(source, (index, format), (range, known, None), stopped)
}

/// 件数と原本バイト数で区切った先頭部分。上限に達した行まで返すため、超過は最後の1行だけ。
/// 件数未満でも終端とは限らない。中止時は部分結果を返さない。
///
/// # Errors
///
/// 読み出しの失敗。
pub fn read_records_prefix<P: Fn() -> bool>(
    source: &Source,
    reading: (&SparseIndex, TextFormat),
    (range, known, byte_limit): (RecordRange, Option<Mark>, usize),
    stopped: P,
) -> Result<RecordWindow, ScanFailure> {
    collect_records(
        source,
        reading,
        (range, known, Some(u64::try_from(byte_limit)?)),
        stopped,
    )
}

fn collect_records<P: Fn() -> bool>(
    source: &Source,
    (index, format): (&SparseIndex, TextFormat),
    (range, known, byte_limit): (RecordRange, Option<Mark>, Option<u64>),
    stopped: P,
) -> Result<RecordWindow, ScanFailure> {
    let mark = starting_mark(source, (index, format), range, known)?;
    let mut records = Vec::new();
    let last = visit_prefix_checked(
        source,
        (index, format),
        (mark, range, byte_limit),
        |event| {
            if stopped() {
                return ControlFlow::Break(());
            }
            match event {
                RecordVisit::Record(record) => records.push(record),
                RecordVisit::Check | RecordVisit::Candidate { .. } | RecordVisit::Skipped(_) => {}
            }
            ControlFlow::Continue(())
        },
    )?;
    if stopped() {
        return Ok(RecordWindow::new(Vec::new(), None));
    }
    Ok(RecordWindow::new(records, last))
}

/// [`read_records`] と同じレコードを、読んだ順に 1 つずつ `visit` に渡す（範囲の全部を一度に持たない・ADR 0033 の決定 2・
/// GitHub Issue #22）。`visit` が `Break` を返せば、そこで止める。
///
/// # Errors
///
/// 読み出しの失敗。
pub fn visit_records<V: FnMut(WindowRecord) -> ControlFlow<()>>(
    source: &Source,
    (index, format): (&SparseIndex, TextFormat),
    range: RecordRange,
    visit: V,
) -> Result<(), ScanFailure> {
    let mark = starting_mark(source, (index, format), range, None)?;
    visit_records_from(source, (index, format), (mark, range), visit).map(|_last| ())
}

/// `range` の最初のレコードの前で最も近い始まり：前に読んで始まりが分かっているレコード `known` が索引の目印より近ければ
/// そちら、無ければ目印、目印も無ければ BOM の後ろ。
fn starting_mark(
    source: &Source,
    (index, format): (&SparseIndex, TextFormat),
    range: RecordRange,
    known: Option<Mark>,
) -> Result<Mark, ScanFailure> {
    let known = known.filter(|known| known.record() <= range.first());
    Ok(match (known, index.mark_at_or_before(range.first())) {
        (Some(known), Some(indexed)) if known.record() > indexed.record() => known,
        (_, Some(indexed)) => indexed,
        // 目印が無ければ BOM の後ろ（レコード 0）。覚えた始まりはそれより前ではないので、あればそちら。
        (Some(known), None) => known,
        (None, None) => nearest_mark(source, index, format, range.first())?,
    })
}

/// レコード `record` の前で最も近い目印。目印が無ければ BOM の後ろ。
///
/// # Errors
///
/// 読み出しの失敗。
pub(crate) fn nearest_mark(
    source: &Source,
    index: &SparseIndex,
    format: TextFormat,
    record: u64,
) -> Result<Mark, ScanFailure> {
    match index.mark_at_or_before(record) {
        Some(mark) => Ok(mark),
        None => Ok(Mark::new(0, source.content_start(format.encoding())?)),
    }
}

/// `range` のレコードを、目印 `mark`（`range` より前）から切って返す。`index` は、上限を超えたレコードの
/// 後ろを探すかと、`Literal` で読み直す引用符の位置に使う（目印は引かない）。
///
/// # Errors
///
/// 読み出しの失敗。
pub(crate) fn read_records_from(
    source: &Source,
    (index, format): (&SparseIndex, TextFormat),
    mark: Mark,
    range: RecordRange,
) -> Result<RecordWindow, ScanFailure> {
    let mut records = Vec::new();
    let last = visit_records_from(source, (index, format), (mark, range), |record| {
        records.push(record);
        ControlFlow::Continue(())
    })?;
    Ok(RecordWindow::new(records, last))
}

/// [`read_records_from`] と同じレコードを、読んだ順に 1 つずつ `visit` に渡す。持つのは、まとめて読む組（合わせて
/// `RECORD_READ_LIMIT` まで）か、上限を超えたレコード 1 つだけ。返すのは、境目を探して見つけた最後のレコードの番号と
/// 始まり（`RecordWindow::last_mark` と同じ）。`visit` が `Break` を返せば、そこで止める。
///
/// # Errors
///
/// 読み出しの失敗。
pub(crate) fn visit_records_from<V: FnMut(WindowRecord) -> ControlFlow<()>>(
    source: &Source,
    reading: (&SparseIndex, TextFormat),
    range: (Mark, RecordRange),
    mut visit: V,
) -> Result<Option<Mark>, ScanFailure> {
    visit_records_checked(source, reading, range, |event| match event {
        RecordVisit::Check | RecordVisit::Candidate { .. } | RecordVisit::Skipped(_) => {
            ControlFlow::Continue(())
        }
        RecordVisit::Record(record) => visit(record),
    })
}

/// 境界を探す各塊の前にも中止を確認する、同じ読み取り経路。
pub(crate) fn visit_records_checked<V: FnMut(RecordVisit<'_>) -> ControlFlow<()>>(
    source: &Source,
    (index, format): (&SparseIndex, TextFormat),
    (mark, range): (Mark, RecordRange),
    visit: V,
) -> Result<Option<Mark>, ScanFailure> {
    visit_prefix_checked(source, (index, format), (mark, range, None), visit)
}

fn visit_prefix_checked<V: FnMut(RecordVisit<'_>) -> ControlFlow<()>>(
    source: &Source,
    (index, format): (&SparseIndex, TextFormat),
    (mark, range, byte_limit): (Mark, RecordRange, Option<u64>),
    mut visit: V,
) -> Result<Option<Mark>, ScanFailure> {
    let dialect = format.dialect();
    let Some(spans) = record_spans(source, (index, dialect), (mark, range, byte_limit), || {
        visit(RecordVisit::Check)
    })?
    else {
        return Ok(None);
    };
    // 境目を探した最後のレコードの番号と始まり（`spans` は範囲の最初のレコードから 1 つずつ続く）。
    let last = spans.last().and_then(|span| {
        let before = u64::try_from(spans.len().checked_sub(1)?).ok()?;
        Some(Mark::new(range.first().checked_add(before)?, span.start()))
    });
    let limit = u64::try_from(RECORD_READ_LIMIT.get())?;
    for batch in batches(&spans, limit) {
        let flow = match batch {
            [span] if !is_short(*span, limit) => {
                match read_one(source, cutting_dialect(index, dialect, *span), *span)? {
                    Some(record) => visit(RecordVisit::Record(record)),
                    None => ControlFlow::Continue(()),
                }
            }
            _ => visit_batch(source, dialect, batch, &mut visit)?,
        };
        if flow.is_break() {
            return Ok(last);
        }
    }
    Ok(last)
}

/// 上限までの長さが分かっているレコードか（まとめて読める）。
fn is_short(span: RecordSpan, limit: u64) -> bool {
    match span.length() {
        RecordLength::Exact(length) => length <= limit,
        RecordLength::MoreThan(_) => false,
    }
}

/// レコードの列を、まとめて 1 回で読む組に分ける。組は、上限以下の長さのレコードが続く所（合わせて上限まで）か、
/// 上限を超えたレコード 1 つ。🔴 レコードごとに原本を読むと、短い行の `--dump` の時間の大半が `pread` になる
/// （GitHub Issue #30）。並びは続いている（次のレコードは前の終わりから始まる・`spans`）。
fn batches(spans: &[RecordSpan], limit: u64) -> Vec<&[RecordSpan]> {
    let mut groups = Vec::new();
    let mut rest = spans;
    while let Some((group, after)) = rest.split_at_checked(batch_length(rest, limit)) {
        if group.is_empty() {
            break;
        }
        groups.push(group);
        rest = after;
    }
    groups
}

/// 先頭から 1 つの組に入るレコードの数。先頭が上限を超えるなら 1。空なら 0。
fn batch_length(spans: &[RecordSpan], limit: u64) -> usize {
    let mut total = 0_u64;
    let short = spans
        .iter()
        .take_while(|span| match span.length() {
            RecordLength::Exact(length) if length <= limit => {
                total = total.saturating_add(length);
                total <= limit
            }
            RecordLength::Exact(_) | RecordLength::MoreThan(_) => false,
        })
        .count();
    short.max(spans.len().min(1))
}

/// 上限以下の長さのレコードが続く組を、1 回で読んで 1 つずつ切る。切り方は `read_one` と同じ。
fn visit_batch<V: FnMut(RecordVisit<'_>) -> ControlFlow<()>>(
    source: &Source,
    dialect: Dialect,
    batch: &[RecordSpan],
    visit: &mut V,
) -> Result<ControlFlow<()>, ScanFailure> {
    let lengths = batch
        .iter()
        .map(|span| match span.length() {
            RecordLength::Exact(length) | RecordLength::MoreThan(length) => usize::try_from(length),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let (Some(first), Some(size)) = (
        batch.first(),
        BlockSize::new(
            lengths
                .iter()
                .fold(0_usize, |sum, &length| sum.saturating_add(length)),
        ),
    ) else {
        return Ok(ControlFlow::Continue(()));
    };
    let bytes = source.read_block(first.start(), size)?;
    let mut at = 0_usize;
    for (span, length) in batch.iter().zip(lengths) {
        let end = at.saturating_add(length);
        let piece = bytes.get(at..end.min(bytes.len())).unwrap_or_default();
        if visit_piece(*span, piece, dialect, visit).is_break() {
            return Ok(ControlFlow::Break(()));
        }
        at = end;
    }
    Ok(ControlFlow::Continue(()))
}

/// 同じ参照分割の前に、全体を読めた行だけを除外できるようにする。
fn visit_piece<V: FnMut(RecordVisit<'_>) -> ControlFlow<()>>(
    span: RecordSpan,
    bytes: &[u8],
    dialect: Dialect,
    visit: &mut V,
) -> ControlFlow<()> {
    let complete =
        u64::try_from(bytes.len()).is_ok_and(|length| span.length() == RecordLength::Exact(length));
    let mut skip = false;
    if complete && !bytes.is_empty() {
        if visit(RecordVisit::Candidate {
            bytes,
            skip: &mut skip,
        })
        .is_break()
        {
            return ControlFlow::Break(());
        }
        if skip {
            return visit(RecordVisit::Skipped(span));
        }
    }
    match cut_piece(span, bytes, dialect) {
        Some(record) => visit(RecordVisit::Record(record)),
        None => ControlFlow::Continue(()),
    }
}

pub(crate) fn cut_piece(span: RecordSpan, bytes: &[u8], dialect: Dialect) -> Option<WindowRecord> {
    let record = Records::new(bytes, dialect).next()?;
    Some(WindowRecord::new(
        span.start(),
        span.length(),
        bytes.to_vec(),
        record,
    ))
}

/// `mark` から切り進めて、`range` の各レコードの始まりと長さ。範囲がファイルの外なら空。
///
/// 終わりは次のレコードの始まりか、ファイルの終わり。範囲の中のレコードが `RECORD_READ_LIMIT` を超えても、
/// 索引がその後ろにレコードを数えていれば、終わりまで切り進めて後ろも返す（読むのは上限まで・GitHub Issue #13）。
/// 🔴 索引が後ろを知らない（作り終える前・最後のレコード）なら、その先は探さずに止める（そのレコードは
/// `MoreThan`）。閉じない引用符でファイルの残り全部が 1 つのレコードになっても、手間は上限で抑えられる
/// （BIG-01・公開前の Issue #23）。手間は索引が既に読んだ長さを超えない。
/// 方言が `UnclosedQuote::Literal` なら、索引が覚えている閉じなかった引用符はその場で、まだ覚えていなければ
/// ファイルの終わりで、引用符の次から読み直す（ADR 0018 の決定 4）。
pub(crate) fn record_spans<R>(
    source: &Source,
    (index, dialect): (&SparseIndex, Dialect),
    (mark, range, byte_limit): (Mark, RecordRange, Option<u64>),
    mut check: R,
) -> Result<Option<Vec<RecordSpan>>, ScanFailure>
where
    R: FnMut() -> ControlFlow<()>,
{
    if range.count() == 0 {
        return Ok(Some(Vec::new()));
    }
    let limit = u64::try_from(RECORD_READ_LIMIT.get())?;
    let skip = range.first().saturating_sub(mark.record());
    let last = skip.saturating_add(u64::try_from(range.count())?);
    let mut starts = RecordStarts::new(dialect, mark.offset());
    let mut wanted: Vec<u64> = Vec::new();
    let mut seen = 0_u64;
    let mut end = mark.offset();
    // 🔴 塊は 64 KiB から倍にしていく（1 MiB まで）。毎回 1 MiB を読むと、空行だけのファイルの `--dump` で
    // 窓ごとに 1 MiB を写す（GitHub Issue #30）。
    let mut size = BlockSize::SIXTY_FOUR_KIBIBYTES;
    loop {
        if check().is_break() {
            return Ok(None);
        }
        let block = source.read_block(starts.position(), size)?;
        size = size.doubled_within(BlockSize::MEBIBYTE);
        if block.is_empty() {
            end = end.max(starts.position());
            if starts.resume_literally().is_some() {
                continue;
            }
            // UTF-16 で奇数の長さの最後の 1 バイトがレコードの頭なら、それも 1 つのレコード（参照実装と同じ）。
            if let Some(start) = starts.finish_input()
                && seen >= skip
                && seen < last
            {
                wanted.push(start);
            }
            return Ok(Some(spans(&wanted, RecordLength::Exact(end))));
        }
        // 🔴 始まりを 1 つずつ取り出し、要る数がそろったらそこで返す。塊の全部を先に切ると、窓ごとに 1 MiB を切る
        // 手間がかかる（空行だけの 100 MB の `--dump` で 575 s・GitHub Issue #23）。
        for start in block.iter().filter_map(|&byte| starts.step(byte)) {
            if seen == last || prefix_full(&wanted, start, byte_limit) {
                return Ok(Some(spans(&wanted, RecordLength::Exact(start))));
            }
            if seen >= skip {
                wanted.push(start);
            }
            seen = seen.saturating_add(1);
        }
        if reread_known_literal(&mut starts, index) {
            continue;
        }
        let long = wanted
            .last()
            .is_some_and(|&start| starts.position().saturating_sub(start) > limit);
        // 今のレコードの番号は mark.record() + seen - 1。索引がその次を数えていなければ止める。
        if long && index.records() <= mark.record().saturating_add(seen) {
            return Ok(Some(spans(&wanted, RecordLength::MoreThan(limit))));
        }
    }
}

/// 上限に達した行の次の始まりで止める。最初の行は必ず含める。
fn prefix_full(wanted: &[u64], start: u64, limit: Option<u64>) -> bool {
    wanted
        .first()
        .zip(limit)
        .is_some_and(|(&first, limit)| start.saturating_sub(first) >= limit)
}

/// 引用の中にいて、その引用符を索引が「入力の終わりまで閉じなかった」と覚えていれば、方言が `Literal` なら
/// 入力の終わりを待たずに引用符の次から読み直す（読み直したら `true`）。
///
/// 索引も同じ状態機械で切っており、閉じなかった引用符から先は入力の終わりまで引用の中にいてレコードの始まりが
/// 無いので、ここで読み直しても、終わりで読み直すのと同じレコードになる。`ToEnd` では何もしない。
fn reread_known_literal(starts: &mut RecordStarts, index: &SparseIndex) -> bool {
    let known = starts
        .unclosed_quote()
        .is_some_and(|quote| index.unclosed_quotes().binary_search(&quote).is_ok());
    known && starts.resume_literally().is_some()
}

/// 始まりの列から、レコードの位置と長さの列を作る。最後のレコードは `tail` で終わる
/// （`Exact` なら次の始まりかファイルの終わりの位置、`MoreThan` なら長さそのもの）。
fn spans(starts: &[u64], tail: RecordLength) -> Vec<RecordSpan> {
    let following = starts.iter().skip(1).map(|&next| RecordLength::Exact(next));
    starts
        .iter()
        .zip(following.chain(core::iter::once(tail)))
        .map(|(&start, end)| match end {
            RecordLength::Exact(end) => {
                RecordSpan::new(start, RecordLength::Exact(end.saturating_sub(start)))
            }
            RecordLength::MoreThan(length) => {
                RecordSpan::new(start, RecordLength::MoreThan(length))
            }
        })
        .collect()
}

/// 1 レコードを、上限までだけ読んで切る。
fn read_one(
    source: &Source,
    dialect: Dialect,
    span: RecordSpan,
) -> Result<Option<WindowRecord>, ScanFailure> {
    let limit = u64::try_from(RECORD_READ_LIMIT.get())?;
    let wanted = match span.length() {
        RecordLength::Exact(length) => length.min(limit),
        RecordLength::MoreThan(_) => limit,
    };
    let Some(size) = BlockSize::new(usize::try_from(wanted)?) else {
        return Ok(None);
    };
    let bytes = source.read_block(span.start(), size)?;
    let record = Records::new(&bytes, dialect).next();
    Ok(record.map(|record| WindowRecord::new(span.start(), span.length(), bytes, record)))
}

/// レコード `span` を切る方言。🔴 上限を超えて先頭だけを読むレコードは、閉じた引用のセルでも切った所に閉じる引用符が
/// 無いので、`Literal` のままだと引用符を文字とみなしてセルの中の区切りで割れる（GitHub Issue #34・210 万字のセルが
/// 349,526 のセルになった）。切り詰めるレコードは厳格（`ToEnd`）に切る。ただし、索引が入力の終わりまで閉じなかったと
/// 覚えている引用符がそのレコードの中にあれば、利用者の選んだ `Literal` のまま切る。
fn cutting_dialect(index: &SparseIndex, dialect: Dialect, span: RecordSpan) -> Dialect {
    let limit = u64::try_from(RECORD_READ_LIMIT.get()).unwrap_or(u64::MAX);
    let end = match span.length() {
        RecordLength::Exact(length) if length <= limit => return dialect,
        RecordLength::Exact(length) => span.start().saturating_add(length),
        RecordLength::MoreThan(_) => u64::MAX,
    };
    let quotes = index.unclosed_quotes();
    let after_start = quotes.partition_point(|&quote| quote < span.start());
    let unclosed_inside = quotes.get(after_start).is_some_and(|&quote| quote < end);
    match dialect.unclosed_quote() {
        UnclosedQuote::Literal if !unclosed_inside => {
            dialect.with_unclosed_quote(UnclosedQuote::ToEnd)
        }
        UnclosedQuote::Literal | UnclosedQuote::ToEnd => dialect,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stoppable_window_checks_during_boundary_search_and_discards_partial_rows() {
        let source = Source::from_bytes(&vec![b'x'; 2 * 1024 * 1024]);
        let calls = core::cell::Cell::new(0_u32);
        let stopped = || {
            calls.set(calls.get().saturating_add(1));
            calls.get() >= 3
        };
        let result = read_records_stoppable(
            &source,
            (
                &SparseIndex::empty(),
                TextFormat::new(
                    nene_ledger_core::text_encoding::TextEncoding::Utf8,
                    nene_ledger_core::dialect::Dialect::rfc4180(),
                ),
            ),
            (RecordRange::new(0, 1), None),
            stopped,
        )
        .unwrap();
        assert!(result.records().is_empty());
        assert!(result.last_mark().is_none());
        assert_eq!(calls.get(), 4);
    }

    #[test]
    fn stoppable_window_without_cancellation_matches_the_canonical_window() {
        let source = Source::from_bytes(b"a,b\r\n1,\"two\nlines\"\r\n3,4\n");
        let index = SparseIndex::empty();
        let format = TextFormat::new(
            nene_ledger_core::text_encoding::TextEncoding::Utf8,
            nene_ledger_core::dialect::Dialect::rfc4180(),
        );
        let range = RecordRange::new(0, 3);
        let expected = read_records_after(&source, &index, format, (range, None)).unwrap();
        let actual =
            read_records_stoppable(&source, (&index, format), (range, None), || false).unwrap();
        assert_eq!(actual, expected);
    }

    fn prefix_format(dialect: Dialect) -> TextFormat {
        TextFormat::new(nene_ledger_core::text_encoding::TextEncoding::Utf8, dialect)
    }

    #[test]
    fn bounded_prefix_counts_from_requested_row_and_includes_the_crossing_row() {
        let source = Source::from_bytes(b"skip,skip\na,b\nc,d\ne,f");
        let index = SparseIndex::empty();
        let format = prefix_format(Dialect::rfc4180());
        for (budget, count) in [(0, 1), (3, 1), (4, 1), (5, 2), (8, 2), (9, 3)] {
            let window = read_records_prefix(
                &source,
                (&index, format),
                (RecordRange::new(1, 9), Some(Mark::new(0, 0)), budget),
                || false,
            )
            .unwrap();
            let expected =
                read_records(&source, &index, format, RecordRange::new(1, count)).unwrap();
            assert_eq!(window, expected, "budget={budget}");
        }
        let empty = read_records_prefix(
            &source,
            (&index, format),
            (RecordRange::new(0, 0), None, 0),
            || false,
        )
        .unwrap();
        assert!(empty.records().is_empty());
    }

    #[test]
    fn bounded_prefixes_join_to_the_same_rows_with_quotes_and_literal_rereading() {
        for input in [
            b"a,b\r\n1,\"two\nlines\"\r\n3,4".as_slice(),
            b"a,b\n1,\"two\n3,4",
        ] {
            for dialect in [
                Dialect::rfc4180(),
                Dialect::rfc4180().with_unclosed_quote(UnclosedQuote::Literal),
            ] {
                assert_prefixes_join(input, dialect);
            }
        }
    }

    fn assert_prefixes_join(input: &[u8], dialect: Dialect) {
        let source = Source::from_bytes(input);
        let index = SparseIndex::empty();
        let format = prefix_format(dialect);
        let expected = read_records(&source, &index, format, RecordRange::new(0, 100)).unwrap();
        for budget in [0, 1, 4, 5, 10, 100] {
            let actual = joined_prefixes(&source, (&index, format), budget);
            assert_eq!(actual, expected.records(), "budget={budget}");
        }
    }

    fn joined_prefixes(
        source: &Source,
        (index, format): (&SparseIndex, TextFormat),
        budget: usize,
    ) -> Vec<WindowRecord> {
        let mut first = 0_u64;
        let mut known = None;
        let mut actual = Vec::new();
        loop {
            let window = read_records_prefix(
                source,
                (index, format),
                (RecordRange::new(first, 100), known, budget),
                || false,
            )
            .unwrap();
            if window.records().is_empty() {
                break;
            }
            first += u64::try_from(window.records().len()).unwrap();
            known = window.last_mark();
            actual.extend_from_slice(window.records());
        }
        actual
    }

    #[test]
    fn bounded_prefix_cancellation_discards_rows_and_mark() {
        let source = Source::from_bytes(&vec![b'x'; 2 * 1024 * 1024]);
        let calls = core::cell::Cell::new(0_u32);
        let window = read_records_prefix(
            &source,
            (&SparseIndex::empty(), prefix_format(Dialect::rfc4180())),
            (RecordRange::new(0, 4096), None, 1024 * 1024),
            || {
                calls.set(calls.get().saturating_add(1));
                calls.get() >= 3
            },
        )
        .unwrap();
        assert!(window.records().is_empty());
        assert!(window.last_mark().is_none());
        assert_eq!(calls.get(), 4);
    }

    fn exact(start: u64, length: u64) -> RecordSpan {
        RecordSpan::new(start, RecordLength::Exact(length))
    }

    fn group_sizes(spans: &[RecordSpan], limit: u64) -> Vec<usize> {
        batches(spans, limit)
            .iter()
            .map(|group| group.len())
            .collect()
    }

    #[test]
    fn short_records_are_grouped_up_to_the_limit() {
        let spans = [exact(0, 4), exact(4, 4), exact(8, 4), exact(12, 4)];
        assert_eq!(group_sizes(&spans, 8), vec![2, 2]);
        assert_eq!(group_sizes(&spans, 16), vec![4]);
        assert_eq!(group_sizes(&spans, 15), vec![3, 1]);
    }

    #[test]
    fn a_record_over_the_limit_stands_alone() {
        let spans = [
            exact(0, 2),
            exact(2, 20),
            RecordSpan::new(22, RecordLength::MoreThan(10)),
            exact(40, 2),
        ];
        assert_eq!(group_sizes(&spans, 10), vec![1, 1, 1, 1]);
        assert!(batches(&[], 10).is_empty());
    }
}
