//! 範囲を塊ごとに読み進めて畳み込む仕事。

// 🔴 中身を `#[cfg(test)]` の mod に入れる（reading.rs と同じ理由）。
#[cfg(test)]
mod folding {
    use core::ops::ControlFlow;
    use std::path::PathBuf;
    use std::sync::Arc;

    use nene_ledger_application::wakeup::Wakeup;
    use nene_ledger_core::dialect::Dialect;
    use nene_ledger_core::text_encoding::TextEncoding;
    use nene_ledger_core::text_format::TextFormat;
    use nene_ledger_core::unclosed_quote::UnclosedQuote;
    use nene_ledger_scan::block_size::BlockSize;
    use nene_ledger_scan::indexed_source::IndexedSource;
    use nene_ledger_scan::indexing::build_index;
    use nene_ledger_scan::range_folding::fold_range;
    use nene_ledger_scan::range_job::RangeJob;
    use nene_ledger_scan::range_outcome::RangeOutcome;
    use nene_ledger_scan::record_fold::RecordFold;
    use nene_ledger_scan::record_range::RecordRange;
    use nene_ledger_scan::source::Source;
    use nene_ledger_scan::sparse_index::SparseIndex;
    use nene_ledger_scan::split_fold::SplitFold;
    use nene_ledger_scan::split_job::SplitJob;
    use nene_ledger_scan::window_record::WindowRecord;
    use nene_ledger_scan::windowing::read_records;

    /// 起こされても何もしない。
    #[derive(Debug)]
    struct Quiet;

    impl Wakeup for Quiet {
        fn wake(&self) {}
    }

    /// 渡されたレコードの番号と中身を残す。
    #[derive(Debug, Default, Clone, PartialEq, Eq)]
    struct Collect(Vec<(u64, Vec<u8>)>);

    impl SplitFold for Collect {
        fn merged(mut self, later: Self) -> Self {
            self.0.extend(later.0);
            self
        }
    }

    /// `from` 以降で最初の、番号が `step` の倍数のレコードを探して止まる。
    #[derive(Debug, Clone, PartialEq, Eq)]
    struct FirstMultiple {
        from: u64,
        step: u64,
        found: Option<u64>,
    }

    impl RecordFold for FirstMultiple {
        fn record(&mut self, number: u64, _record: &WindowRecord) {
            if self.found.is_none() && number >= self.from && number.is_multiple_of(self.step) {
                self.found = Some(number);
            }
        }

        fn is_done(&self) -> bool {
            self.found.is_some()
        }
    }

    impl SplitFold for FirstMultiple {
        fn merged(self, later: Self) -> Self {
            Self {
                found: self.found.or(later.found),
                ..self
            }
        }
    }

    impl RecordFold for Collect {
        fn record(&mut self, number: u64, record: &WindowRecord) {
            self.0.push((number, record.bytes().to_vec()));
        }
    }

    fn path(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("folding-{name}.csv"))
    }

    fn sample(rows: usize) -> Vec<u8> {
        let mut out = Vec::new();
        for row in 0..rows {
            out.extend_from_slice(format!("{row},\"東京\n都\",x\r\n").as_bytes());
        }
        out
    }

    fn utf8() -> TextFormat {
        TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180())
    }

    fn from(name: &str, rows: usize, index: SparseIndex) -> IndexedSource {
        std::fs::write(path(name), sample(rows)).unwrap();
        IndexedSource::new(Source::open(&path(name)).unwrap(), index, utf8())
    }

    fn whole(from: &IndexedSource, range: RecordRange) -> Vec<(u64, Vec<u8>)> {
        let window = read_records(from.source(), from.index(), from.format(), range).unwrap();
        window
            .records()
            .iter()
            .zip(range.first()..)
            .map(|(record, number)| (number, record.bytes().to_vec()))
            .collect()
    }

    #[test]
    fn chunks_give_the_same_records_as_one_read_with_or_without_an_index() {
        let plain = from("plain", 3000, SparseIndex::empty());
        let index = build_index(plain.source(), utf8(), BlockSize::MEBIBYTE, |_| {
            ControlFlow::Continue(())
        })
        .unwrap();
        let indexed = match index {
            nene_ledger_scan::index_outcome::IndexOutcome::Finished(index) => {
                from("indexed", 3000, index)
            }
            nene_ledger_scan::index_outcome::IndexOutcome::Cancelled => panic!("止まった"),
        };
        // 範囲がファイルの終わりを越えても、ある分だけ。
        let ranges = [RecordRange::new(0, 3000), RecordRange::new(1500, 2000)];
        for source in [&plain, &indexed] {
            for (range, size) in ranges
                .iter()
                .flat_map(|&range| [7_usize, 1024, 5000].map(|size| (range, size)))
            {
                assert_chunks_match(source, range, size);
            }
        }
    }

    /// `size` ずつの塊で畳み込んでも、一度に読んだのと同じレコードが同じ順で渡り、進み具合が増えていく。
    fn assert_chunks_match(source: &IndexedSource, range: RecordRange, size: usize) {
        let expected = whole(source, range);
        let mut collect = Collect::default();
        let mut reports = Vec::new();
        let flow = fold_range(source, range.chunks(size), &mut collect, |done| {
            reports.push(done);
            ControlFlow::Continue(())
        })
        .unwrap();
        assert_eq!(flow, ControlFlow::Continue(()));
        assert_eq!(collect.0, expected, "塊 {size}");
        assert!(reports.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(reports.last().copied(), u64::try_from(expected.len()).ok());
    }

    /// 30 万行を索引付きで書いた原本（分けて畳み込む見本）。見本のファイルの名前 `name` はテストごとに替える
    /// （同じファイルを並列のテストが書き直し合わないように・Issue #159）。
    fn indexed_split(name: &str) -> IndexedSource {
        let rows = 300_000;
        let plain = from(name, rows, SparseIndex::empty());
        let built = build_index(plain.source(), utf8(), BlockSize::MEBIBYTE, |_| {
            ControlFlow::Continue(())
        });
        match built.unwrap() {
            nene_ledger_scan::index_outcome::IndexOutcome::Finished(index) => {
                from(name, rows, index)
            }
            nene_ledger_scan::index_outcome::IndexOutcome::Cancelled => panic!("止まった"),
        }
    }

    /// `fold` を `parts` 個までに分けて、`first` から終わりまで畳み込み、分けた数と結果を返す。
    fn split_run<F: SplitFold>(
        source: &IndexedSource,
        first: u64,
        (fold, parts): (F, usize),
    ) -> (usize, F) {
        let wakeup: Arc<dyn Wakeup> = Arc::new(Quiet);
        let range = RecordRange::new(first, usize::MAX);
        let mut job = SplitJob::spawn(source, range, (fold, parts), &wakeup).unwrap();
        let outcome = loop {
            if let Some(outcome) = job.take_result() {
                break outcome;
            }
            std::thread::yield_now();
        };
        match outcome.unwrap() {
            RangeOutcome::Finished(merged) => (job.part_count(), merged),
            RangeOutcome::Cancelled => panic!("止めていない"),
        }
    }

    /// 範囲をいくつに分けて並列に畳み込んでも、合わせた結果は 1 つのスレッドで先頭から畳み込んだのと同じ
    /// （QLT-008・ADR 0030 の決定 4）。
    #[test]
    fn a_split_fold_merges_to_the_same_result_for_any_number_of_parts() {
        let source = indexed_split("split-merge");
        let (one, whole) = split_run(&source, 10, (Collect::default(), 1));
        assert_eq!(one, 1);
        for parts in [2, 3, 8] {
            let (count, split) = split_run(&source, 10, (Collect::default(), parts));
            assert!(count > 1, "{parts} に分けたはず");
            assert_eq!(split, whole);
        }
    }

    /// 前の部分で見つければ、後ろの部分の結果は使わない。答えは分けた数に依らない。
    #[test]
    fn a_split_search_finds_the_earliest_match_for_any_number_of_parts() {
        let source = indexed_split("split-search");
        let first = FirstMultiple {
            from: 200_001,
            step: 9_973,
            found: None,
        };
        for parts in [1, 2, 4, 8] {
            let (_, fold) = split_run(&source, 0, (first.clone(), parts));
            assert_eq!(fold.found, Some(209_433), "{parts}");
        }
    }

    /// 分割前に行を除いても、番号・進み具合・停止位置は原本の番号を使う。
    struct Skipping {
        every: u64,
        stop: Option<u64>,
        seen: Vec<u64>,
    }

    impl RecordFold for Skipping {
        fn skips_record(&self, number: u64, bytes: &[u8]) -> bool {
            assert!(bytes.starts_with(format!("{number},").as_bytes()));
            self.every == 0 || !number.is_multiple_of(self.every)
        }

        fn record(&mut self, number: u64, _record: &WindowRecord) {
            self.seen.push(number);
        }

        fn is_done(&self) -> bool {
            self.stop
                .is_some_and(|stop| self.seen.last() == Some(&stop))
        }
    }

    #[test]
    fn skipped_records_still_advance_numbers_marks_and_progress() {
        let plain = from("skip-plain", 3000, SparseIndex::empty());
        let outcome = build_index(plain.source(), utf8(), BlockSize::MEBIBYTE, |_| {
            ControlFlow::Continue(())
        })
        .unwrap();
        let index = match outcome {
            nene_ledger_scan::index_outcome::IndexOutcome::Finished(index) => index,
            nene_ledger_scan::index_outcome::IndexOutcome::Cancelled => panic!("止めていない"),
        };
        let indexed = from("skip-indexed", 3000, index);
        for source in [&plain, &indexed] {
            let cases = [0_u64, 1500].into_iter().flat_map(|first| {
                [7_usize, 1024, 5000]
                    .into_iter()
                    .flat_map(move |size| [0_u64, 7].map(|every| (first, size, every)))
            });
            for (first, size, every) in cases {
                assert_skipping(source, first, size, every);
            }
        }
    }

    fn assert_skipping(source: &IndexedSource, first: u64, size: usize, every: u64) {
        let mut fold = Skipping {
            every,
            stop: None,
            seen: Vec::new(),
        };
        let mut reports = Vec::new();
        let flow = fold_range(
            source,
            RecordRange::new(first, 3500).chunks(size),
            &mut fold,
            |done| {
                reports.push(done);
                ControlFlow::Continue(())
            },
        )
        .unwrap();
        let expected: Vec<u64> = (first..3000)
            .filter(|number| every != 0 && number.is_multiple_of(every))
            .collect();
        assert_eq!(flow, ControlFlow::Continue(()));
        assert_eq!(fold.seen, expected);
        assert_eq!(reports.last(), Some(&(3000 - first)));
        assert!(reports.windows(2).all(|pair| pair[0] <= pair[1]));
    }

    #[test]
    fn skipped_records_check_cancellation_by_bytes_before_chunk_end() {
        let value = "a".repeat(BlockSize::MEBIBYTE.get() / 2 - 3);
        let input = format!("0,{value}\n1,{value}\n2,{value}\n");
        let source = IndexedSource::new(
            Source::from_bytes(input.as_bytes()),
            SparseIndex::empty(),
            utf8(),
        );
        let mut fold = Skipping {
            every: 0,
            stop: None,
            seen: Vec::new(),
        };
        let mut reports = Vec::new();
        let flow = fold_range(
            &source,
            RecordRange::new(0, 3).chunks(3),
            &mut fold,
            |done| {
                reports.push(done);
                ControlFlow::Break(())
            },
        )
        .unwrap();
        assert_eq!(flow, ControlFlow::Break(()));
        assert_eq!(reports, [2]);
        assert!(fold.seen.is_empty());
    }

    #[test]
    fn skipped_records_keep_early_completion_and_cancellation() {
        let source = from("skip-stop", 3000, SparseIndex::empty());
        let mut fold = Skipping {
            every: 7,
            stop: Some(1239),
            seen: Vec::new(),
        };
        let flow = fold_range(
            &source,
            RecordRange::new(0, 3000).chunks(1024),
            &mut fold,
            |_| ControlFlow::Continue(()),
        )
        .unwrap();
        assert_eq!(flow, ControlFlow::Continue(()));
        assert_eq!(fold.seen, (0..=1239).step_by(7).collect::<Vec<u64>>());
        let mut cancelled_fold = Skipping {
            every: 7,
            stop: None,
            seen: Vec::new(),
        };
        let cancelled_flow = fold_range(
            &source,
            RecordRange::new(0, 3000).chunks(7),
            &mut cancelled_fold,
            |done| {
                if done >= 14 {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            },
        )
        .unwrap();
        assert_eq!(cancelled_flow, ControlFlow::Break(()));
        assert_eq!(cancelled_fold.seen, vec![0, 7]);
    }

    #[test]
    fn skipped_short_records_around_long_and_literal_records_keep_their_numbers() {
        use nene_ledger_core::unclosed_quote::UnclosedQuote;
        use nene_ledger_scan::index_outcome::IndexOutcome;
        use nene_ledger_scan::window_record::RECORD_READ_LIMIT;

        for (reading, closed) in [
            (UnclosedQuote::ToEnd, true),
            (UnclosedQuote::Literal, true),
            (UnclosedQuote::Literal, false),
        ] {
            let mut bytes = b"0,keep\n1,skip\n2,\"".to_vec();
            bytes.resize(bytes.len() + RECORD_READ_LIMIT.get() + 32, b'x');
            if closed {
                bytes.push(b'"');
            }
            bytes.extend_from_slice(b"\n3,skip\n4,keep\n");
            let format = TextFormat::new(
                TextEncoding::Utf8,
                Dialect::rfc4180().with_unclosed_quote(reading),
            );
            let source = Source::from_bytes(&bytes);
            let index = match build_index(&source, format, BlockSize::MEBIBYTE, |_| {
                ControlFlow::Continue(())
            })
            .unwrap()
            {
                IndexOutcome::Finished(index) => index,
                IndexOutcome::Cancelled => panic!("止めていない"),
            };
            assert_eq!(index.records(), 5);
            let from = IndexedSource::new(source, index, format);
            for size in [1_usize, 2, 3, 10] {
                let mut fold = Skipping {
                    every: 2,
                    stop: None,
                    seen: Vec::new(),
                };
                let mut reports = Vec::new();
                assert_eq!(
                    fold_range(
                        &from,
                        RecordRange::new(0, 10).chunks(size),
                        &mut fold,
                        |done| {
                            reports.push(done);
                            ControlFlow::Continue(())
                        }
                    )
                    .unwrap(),
                    ControlFlow::Continue(())
                );
                assert_eq!(fold.seen, vec![0, 2, 4], "{reading:?} {closed} {size}");
                assert_eq!(reports.last(), Some(&5));
            }
        }
    }

    /// レコードの番号 `stop` まで受け取ったら、もう要らないと言う。
    #[derive(Debug, Default)]
    struct Until {
        stop: u64,
        seen: Vec<u64>,
    }

    impl RecordFold for Until {
        fn record(&mut self, number: u64, _record: &WindowRecord) {
            self.seen.push(number);
        }

        fn is_done(&self) -> bool {
            self.seen.last() == Some(&self.stop)
        }
    }

    /// 畳み込みが「もう要らない」と言えば、塊の途中でも残りを読まずに終える（中止ではない・ADR 0030 の決定 4）。
    #[test]
    fn a_fold_that_is_done_ends_without_reading_the_rest() {
        let plain = from("until", 3000, SparseIndex::empty());
        let mut until = Until {
            stop: 1234,
            seen: Vec::new(),
        };
        let mut reports = Vec::new();
        let flow = fold_range(
            &plain,
            RecordRange::new(1000, 2000).chunks(100),
            &mut until,
            |done| {
                reports.push(done);
                ControlFlow::Continue(())
            },
        );
        assert_eq!(flow.unwrap(), ControlFlow::Continue(()));
        assert_eq!(until.seen.first(), Some(&1000));
        assert_eq!(until.seen.last(), Some(&1234));
        assert_eq!(until.seen.len(), 235);
        assert_eq!(reports.last(), Some(&200));
    }

    #[test]
    fn a_break_stops_after_the_chunk() {
        let source = from("break", 100, SparseIndex::empty());
        let mut collect = Collect::default();
        let flow = fold_range(
            &source,
            RecordRange::new(0, 100).chunks(10),
            &mut collect,
            |_| ControlFlow::Break(()),
        )
        .unwrap();
        assert_eq!(flow, ControlFlow::Break(()));
        assert_eq!(collect.0.len(), 10);
    }

    #[test]
    fn the_job_runs_to_the_end_and_reports_the_records() {
        let source = from("job", 10_000, SparseIndex::empty());
        let job = RangeJob::spawn(
            source,
            RecordRange::new(5, 9_000),
            Collect::default(),
            Arc::new(Quiet),
        )
        .unwrap();
        let progress = loop {
            let progress = job.progress();
            if progress.done() == progress.total() {
                break progress;
            }
            std::thread::yield_now();
        };
        assert_eq!(progress.total(), 9_000);
        let RangeOutcome::Finished(collect) = job.wait().unwrap() else {
            panic!("止まった");
        };
        assert_eq!(collect.0.len(), 9_000);
        assert_eq!(collect.0.first().map(|(number, _)| *number), Some(5));
    }

    #[test]
    fn a_cancelled_job_returns_no_result() {
        let source = from("cancel", 200_000, SparseIndex::empty());
        let job = RangeJob::spawn(
            source,
            RecordRange::new(0, 200_000),
            Collect::default(),
            Arc::new(Quiet),
        )
        .unwrap();
        job.cancel();
        assert_eq!(job.wait().unwrap(), RangeOutcome::Cancelled);
    }

    /// 作り終えた索引で、`input` を `dialect` で読む。
    fn indexed(name: &str, input: &[u8], dialect: Dialect) -> IndexedSource {
        std::fs::write(path(name), input).unwrap();
        let format = TextFormat::new(TextEncoding::Utf8, dialect);
        let source = Source::open(&path(name)).unwrap();
        let outcome = build_index(&source, format, BlockSize::MEBIBYTE, |_| {
            ControlFlow::Continue(())
        })
        .unwrap();
        let nene_ledger_scan::index_outcome::IndexOutcome::Finished(index) = outcome else {
            panic!("止まった");
        };
        IndexedSource::new(source, index, format)
    }

    /// 索引が数えたレコードを全部、どの塊の大きさでも畳み込み、進み具合もその数で終わる。
    /// 塊ごとに原本を読み直すので、レコードの多いファイルでは小さな塊を使わない。
    fn assert_folds_every_record(from: &IndexedSource, sizes: &[usize]) {
        let total = from.index().records();
        let range = RecordRange::new(0, usize::try_from(total).unwrap());
        for &size in sizes {
            assert_chunks_match(from, range, size);
            assert_eq!(whole(from, range).len(), range.count(), "塊 {size}");
        }
    }

    #[test]
    fn the_records_after_a_long_closed_cell_are_folded() {
        // 2 MiB の閉じた引用のセルの後ろに 8 レコード（GitHub Issue #13 の 1。直す前は 2 件で「数え終えた」）。
        let mut input = b"h1,h2\n1,\"".to_vec();
        input.extend(core::iter::repeat_n(b'z', 2 << 20_u32));
        input.extend(b"\"\n");
        for row in 2..10_u32 {
            input.extend(format!("{row},x\n").as_bytes());
        }
        let from = indexed("long-closed-cell", &input, Dialect::rfc4180());
        assert_eq!(from.index().records(), 10);
        assert_folds_every_record(&from, &[1, 3, 1024]);
    }

    #[test]
    fn a_long_record_between_short_ones_does_not_end_the_fold() {
        // 見出し・短い 5 行・3 MiB の 1 行・短い 4 行（11 レコード。直す前は 6 件で「数え終えた」）。
        let mut input = b"id,v\n".to_vec();
        for row in 0..5_u32 {
            input.extend(format!("{row},a\n").as_bytes());
        }
        input.extend(b"5,");
        input.extend(core::iter::repeat_n(b'w', 3 << 20_u32));
        input.extend(b"\n");
        for row in 6..10_u32 {
            input.extend(format!("{row},b\n").as_bytes());
        }
        let from = indexed("long-unquoted", &input, Dialect::rfc4180());
        assert_eq!(from.index().records(), 11);
        assert_folds_every_record(&from, &[1, 2, 4096]);
    }

    #[test]
    fn the_records_after_a_long_literal_quote_are_folded() {
        // `Literal` で、1 MiB を超えて閉じない引用符の後ろ（GitHub Issue #13 の 2）。
        let mut input = b"a\n\"b\n".to_vec();
        input.extend(b"x,y\n".repeat(300_000));
        let literal = Dialect::rfc4180().with_unclosed_quote(UnclosedQuote::Literal);
        let from = indexed("long-literal", &input, literal);
        assert_eq!(from.index().records(), 300_002);
        assert_folds_every_record(&from, &[4096, 100_000]);
    }
    struct Waiting(std::sync::mpsc::Sender<()>);
    impl RecordFold for Waiting {
        fn record(&mut self, _number: u64, _record: &WindowRecord) {}
        fn record_checked<R: FnMut() -> ControlFlow<()>>(
            &mut self,
            _number: u64,
            _record: &WindowRecord,
            mut report: R,
        ) -> ControlFlow<()> {
            self.0.send(()).unwrap();
            loop {
                report()?;
            }
        }
        fn is_done(&self) -> bool {
            true
        }
    }
    /// 必ずセル内へ入ってから取消を送る。待ち時間の閾値に依存しない。
    #[test]
    fn a_job_cancelled_inside_a_record_discards_even_a_finished_fold() {
        let (entered, arrived) = std::sync::mpsc::channel();
        let source = from("cancel-inside", 1, SparseIndex::empty());
        let job = RangeJob::spawn(
            source,
            RecordRange::new(0, 1),
            Waiting(entered),
            Arc::new(Quiet),
        )
        .unwrap();
        arrived
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
        job.cancel();
        assert!(matches!(job.wait().unwrap(), RangeOutcome::Cancelled));
    }
}
