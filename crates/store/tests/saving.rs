//! 保存の手順を、一時フォルダの実ファイルで確かめる（ADR 0025・SAVE-01・KEEP-02）。

// 🔴 中身を `#[cfg(test)]` の mod に入れる。補助の関数も clippy.toml の「テストは免除」に入る（RS-005）。
#[cfg(test)]
mod saving {
    use std::io::ErrorKind;
    use std::path::{Path, PathBuf};

    use nene_ledger_application::replace_failure::ReplaceFailure;
    use nene_ledger_application::replacing::Replacing;
    use nene_ledger_application::save_target::SaveTarget;
    use nene_ledger_application::source_bytes::SourceBytes;
    use nene_ledger_core::plan_sink::PlanSink;
    use nene_ledger_core::save_plan::SavePlan;
    use nene_ledger_core::text_encoding::TextEncoding;
    use nene_ledger_store::rename_replacing::RenameReplacing;
    use nene_ledger_store::save_failure::SaveFailure;
    use nene_ledger_store::saving::{discard, retry_replace, save, save_streamed};
    use nene_ledger_store::stamping::stamp_of;

    /// テストごとに別のフォルダ（テストは並列に走る）。
    fn folder(name: &str) -> PathBuf {
        let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("store-{name}"));
        drop(std::fs::remove_dir_all(&path));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    /// 記憶の中の原本。
    struct Bytes(Vec<u8>);

    impl SourceBytes for Bytes {
        type Failure = ErrorKind;

        fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> Result<usize, ErrorKind> {
            let start = usize::try_from(offset)
                .unwrap_or(usize::MAX)
                .min(self.0.len());
            let rest = &self.0[start..];
            let count = rest.len().min(buffer.len());
            buffer[..count].copy_from_slice(&rest[..count]);
            Ok(count)
        }
    }

    /// いつも失敗する置き換え。
    struct Refusing(ReplaceFailure);

    impl Replacing for Refusing {
        type Location = Path;

        fn replace(&self, _: &Path, _: &Path) -> Result<(), ReplaceFailure> {
            Err(self.0)
        }
    }

    fn whole(length: usize) -> SavePlan {
        let mut plan = SavePlan::empty();
        plan.copy(0, u64::try_from(length).unwrap());
        plan
    }

    fn leftovers(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| {
                Path::new(name)
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("tmp"))
            })
            .collect();
        names.sort();
        names
    }

    fn saved_text(target: &Path, text: &str, encoding: TextEncoding) -> Result<(), SaveFailure> {
        let mut plan = SavePlan::empty();
        plan.text(text);
        save(
            target,
            (
                &plan,
                encoding,
                SaveTarget::Existing(stamp_of(target).map_err(SaveFailure::Target)?),
            ),
            &mut Bytes(Vec::new()),
            &RenameReplacing,
        )
        .map(|_stamp| ())
    }

    #[test]
    fn saving_without_edits_writes_the_same_bytes_and_leaves_nothing_behind() {
        let dir = folder("unchanged");
        let original = b"\xEF\xBB\xBFid,name\r\n0012,\"a\"\"b\"\r\nlast".to_vec();
        let target = dir.join("t.csv");
        std::fs::write(&target, &original).unwrap();
        let mut source = Bytes(original.clone());
        let plan = whole(original.len());
        save(
            &target,
            (
                &plan,
                TextEncoding::Utf8WithBom,
                SaveTarget::Existing(stamp_of(&target).unwrap()),
            ),
            &mut source,
            &RenameReplacing,
        )
        .unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), original);
        assert!(leftovers(&dir).is_empty());
    }

    #[test]
    fn copies_longer_than_one_chunk_are_written_whole() {
        let dir = folder("long");
        let original: Vec<u8> = (0..3_000_000_u32)
            .map(|n| b"abc,\n"[usize::try_from(n % 5).unwrap()])
            .collect();
        let target = dir.join("t.csv");
        std::fs::write(&target, &original).unwrap();
        let mut plan = SavePlan::empty();
        plan.copy(0, 1_500_000);
        plan.text("X");
        plan.copy(1_500_001, 1_499_999);
        save(
            &target,
            (
                &plan,
                TextEncoding::Utf8,
                SaveTarget::Existing(stamp_of(&target).unwrap()),
            ),
            &mut Bytes(original.clone()),
            &RenameReplacing,
        )
        .unwrap();
        let mut expected = original;
        expected[1_500_000] = b'X';
        assert_eq!(std::fs::read(&target).unwrap(), expected);
    }

    #[test]
    fn long_utf8_plan_keeps_every_byte_of_the_merged_text() {
        use std::io::Read;
        let dir = folder("long-utf8");
        let target = dir.join("t.csv");
        let block = "東京\r\n".repeat(1024);
        let mut plan = SavePlan::empty();
        for _ in 0_i32..1_024_i32 {
            plan.text(&block);
        }
        assert_eq!(plan.steps().len(), 1);
        save(
            &target,
            (&plan, TextEncoding::Utf8, SaveTarget::Absent),
            &mut Bytes(Vec::new()),
            &RenameReplacing,
        )
        .unwrap();
        let mut file = std::fs::File::open(&target).unwrap();
        let mut buf = vec![0_u8; block.len()];
        for _ in 0_i32..1_024_i32 {
            file.read_exact(&mut buf).unwrap();
            assert_eq!(buf, block.as_bytes());
        }
        assert_eq!(file.read(&mut buf).unwrap(), 0);
        assert!(leftovers(&dir).is_empty());
    }

    #[test]
    fn a_rewritten_cell_is_encoded_in_the_file_encoding() {
        let dir = folder("sjis");
        let original = b"a,\x93\xfa\r\nb,c\r\n".to_vec();
        let target = dir.join("t.csv");
        std::fs::write(&target, &original).unwrap();
        let mut plan = SavePlan::empty();
        plan.copy(0, 8);
        plan.text("本");
        plan.copy(9, 2);
        let mut source = Bytes(original);
        save(
            &target,
            (
                &plan,
                TextEncoding::ShiftJis,
                SaveTarget::Existing(stamp_of(&target).unwrap()),
            ),
            &mut source,
            &RenameReplacing,
        )
        .unwrap();
        assert_eq!(
            std::fs::read(&target).unwrap(),
            b"a,\x93\xfa\r\nb,\x96\x7b\r\n"
        );
    }

    #[test]
    fn an_unrepresentable_value_writes_nothing() {
        let dir = folder("unrepresentable");
        let target = dir.join("t.csv");
        std::fs::write(&target, b"a\n").unwrap();
        let failure = saved_text(&target, "😀", TextEncoding::ShiftJis);
        assert_eq!(
            failure,
            Err(SaveFailure::Unrepresentable(String::from("😀")))
        );
        assert_eq!(std::fs::read(&target).unwrap(), b"a\n");
        assert!(leftovers(&dir).is_empty());
    }

    #[test]
    fn saving_distant_short_copies_reads_bounded_blocks_and_preserves_exact_bytes() {
        struct Measured(Bytes, Vec<(u64, usize)>);
        impl SourceBytes for Measured {
            type Failure = ErrorKind;
            fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> Result<usize, ErrorKind> {
                self.1.push((offset, buffer.len()));
                self.0.read_at(offset, buffer)
            }
        }
        let dir = folder("distant");
        let target = dir.join("distant.csv");
        let mut source = Measured(
            Bytes((0..=250_u8).cycle().take(3 * 1024 * 1024).collect()),
            Vec::new(),
        );
        let mut plan = SavePlan::empty();
        let mut expected = Vec::new();
        for (at, len) in [
            (0_usize, 3_usize),
            (2_097_150, 8),
            (2_097_140, 7),
            (4_100, 4),
            (4_096, 3),
        ] {
            plan.copy(u64::try_from(at).unwrap(), u64::try_from(len).unwrap());
            expected.extend_from_slice(&source.0.0[at..at + len]);
        }
        save(
            &target,
            (&plan, TextEncoding::Utf8, SaveTarget::Absent),
            &mut source,
            &RenameReplacing,
        )
        .unwrap();
        assert_eq!(std::fs::read(target).unwrap(), expected);
        assert_eq!(source.1, [(0, 1_048_576), (2_093_056, 4102), (4096, 4096)]);
        source.1.clear();
        let sequential = dir.join("sequential.csv");
        save(
            &sequential,
            (
                &whole(source.0.0.len()),
                TextEncoding::Utf8,
                SaveTarget::Absent,
            ),
            &mut source,
            &RenameReplacing,
        )
        .unwrap();
        assert_eq!(
            source.1,
            [
                (0, 1_048_576),
                (1_048_576, 1_048_576),
                (2_097_152, 1_048_576)
            ]
        );
        assert_eq!(std::fs::read(sequential).unwrap(), source.0.0);
    }

    #[test]
    fn saving_distant_short_copy_rejects_a_shortened_source_at_the_boundary() {
        let dir = folder("distant-short");
        let target = dir.join("new.csv");
        let mut plan = SavePlan::empty();
        plan.copy(8190, 6);
        let mut source = Bytes(vec![b'x'; 8193]);
        let result = save(
            &target,
            (&plan, TextEncoding::Utf8, SaveTarget::Absent),
            &mut source,
            &RenameReplacing,
        );
        assert_eq!(result, Err(SaveFailure::SourceShrank));
        assert!(!target.exists());
        assert!(leftovers(&dir).is_empty());
    }

    /// 2 バイトずつ返し、2 回目の読み出しだけ指定のエラーを返す。
    struct ShortReads {
        bytes: Bytes,
        failure: Option<ErrorKind>,
        offsets: Vec<u64>,
    }

    impl SourceBytes for ShortReads {
        type Failure = ErrorKind;

        fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> Result<usize, ErrorKind> {
            self.offsets.push(offset);
            if offset == 2
                && let Some(kind) = self.failure.take()
            {
                return Err(kind);
            }
            let limit = buffer.len().min(2);
            self.bytes.read_at(offset, &mut buffer[..limit])
        }
    }

    #[test]
    fn short_reads_retry_only_interrupted_and_preserve_the_original_on_failure() {
        let dir = folder("short-reads");
        let target = dir.join("t.csv");
        let original = "日本\r\n".as_bytes();
        let mut plan = SavePlan::empty();
        plan.text("1,");
        plan.copy(0, u64::try_from(original.len()).unwrap());
        for kind in [ErrorKind::Interrupted, ErrorKind::PermissionDenied] {
            std::fs::write(&target, original).unwrap();
            let mut source = ShortReads {
                bytes: Bytes(original.to_vec()),
                failure: Some(kind),
                offsets: Vec::new(),
            };
            let result = save(
                &target,
                (
                    &plan,
                    TextEncoding::Utf8,
                    SaveTarget::Existing(stamp_of(&target).unwrap()),
                ),
                &mut source,
                &RenameReplacing,
            );
            let saved = std::fs::read(&target).unwrap();
            if kind == ErrorKind::Interrupted {
                result.unwrap();
                assert_eq!(source.offsets, [0, 2, 2, 4, 6, 8]);
                assert_eq!(saved, "1,日本\r\n".as_bytes());
            } else {
                assert_eq!(result, Err(SaveFailure::Read(kind)));
                assert_eq!(source.offsets, [0, 2]);
                assert_eq!(saved, original);
            }
            assert!(leftovers(&dir).is_empty());
        }
    }

    #[test]
    fn a_shrunk_source_stops_the_save_and_removes_the_temporary_file() {
        let dir = folder("shrunk");
        let target = dir.join("t.csv");
        std::fs::write(&target, b"abcdef").unwrap();
        let mut source = Bytes(b"abc".to_vec());
        let failure = save(
            &target,
            (
                &whole(6),
                TextEncoding::Utf8,
                SaveTarget::Existing(stamp_of(&target).unwrap()),
            ),
            &mut source,
            &RenameReplacing,
        );
        assert_eq!(failure, Err(SaveFailure::SourceShrank));
        assert_eq!(std::fs::read(&target).unwrap(), b"abcdef");
        assert!(leftovers(&dir).is_empty());
    }

    #[test]
    fn a_failed_replacement_keeps_the_original_and_the_temporary_file() {
        let dir = folder("locked");
        let target = dir.join("t.csv");
        std::fs::write(&target, b"old\n").unwrap();
        let mut plan = SavePlan::empty();
        plan.text("new\n");
        let refusing = Refusing(ReplaceFailure::Locked);
        let failure = save(
            &target,
            (
                &plan,
                TextEncoding::Utf8,
                SaveTarget::Existing(stamp_of(&target).unwrap()),
            ),
            &mut Bytes(Vec::new()),
            &refusing,
        );
        let Err(SaveFailure::Replace {
            failure: ReplaceFailure::Locked,
            temporary,
        }) = failure
        else {
            panic!("{failure:?}");
        };
        assert_eq!(std::fs::read(&target).unwrap(), b"old\n");
        assert_eq!(std::fs::read(&temporary).unwrap(), b"new\n");
        assert_eq!(leftovers(&dir).len(), 1);
        retry_replace(&RenameReplacing, temporary, &target).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"new\n");
        assert!(leftovers(&dir).is_empty());
        discard(&dir.join("absent.tmp"));
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_saves_its_target_and_hard_links_are_refused() {
        let dir = folder("links");
        let real = dir.join("real.csv");
        std::fs::write(&real, b"x\n").unwrap();
        let link = dir.join("link.csv");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        saved_text(&link, "y\n", TextEncoding::Utf8).unwrap();
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read(&real).unwrap(), b"y\n");
        let hard = dir.join("hard.csv");
        std::fs::hard_link(&real, &hard).unwrap();
        let failure = saved_text(&hard, "z\n", TextEncoding::Utf8);
        assert_eq!(failure, Err(SaveFailure::HardLinked(2)));
        assert_eq!(std::fs::read(&real).unwrap(), b"y\n");
    }

    #[cfg(unix)]
    #[test]
    fn the_permissions_of_the_original_are_kept() {
        use std::os::unix::fs::PermissionsExt;
        let dir = folder("mode");
        let target = dir.join("t.csv");
        std::fs::write(&target, b"a\n").unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o640)).unwrap();
        let mut source = Bytes(b"a\n".to_vec());
        save(
            &target,
            (
                &whole(2),
                TextEncoding::Utf8,
                SaveTarget::Existing(stamp_of(&target).unwrap()),
            ),
            &mut source,
            &RenameReplacing,
        )
        .unwrap();
        let mode = std::fs::metadata(&target).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o640);
    }

    #[test]
    fn a_file_changed_after_opening_is_not_overwritten() {
        let dir = folder("changed");
        let target = dir.join("t.csv");
        std::fs::write(&target, b"a,b\n").unwrap();
        let opened = stamp_of(&target).unwrap();
        std::fs::write(&target, b"a,b,c\n").unwrap();
        let mut plan = SavePlan::empty();
        plan.text("x\n");
        let failure = save(
            &target,
            (&plan, TextEncoding::Utf8, SaveTarget::Existing(opened)),
            &mut Bytes(Vec::new()),
            &RenameReplacing,
        );
        assert_eq!(failure, Err(SaveFailure::ChangedOutside));
        assert_eq!(std::fs::read(&target).unwrap(), b"a,b,c\n");
        assert!(leftovers(&dir).is_empty());
    }

    /// 書いている間に外から変えられたら、置き換えない（原本を読むポートの中で原本を書き換えて再現する）。
    struct Meddling {
        target: PathBuf,
        bytes: Vec<u8>,
    }

    impl SourceBytes for Meddling {
        type Failure = ErrorKind;

        fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> Result<usize, ErrorKind> {
            std::fs::write(&self.target, b"changed while saving\n")
                .map_err(|error| error.kind())?;
            Bytes(self.bytes.clone()).read_at(offset, buffer)
        }
    }

    #[test]
    fn a_change_while_writing_stops_before_the_replacement() {
        let dir = folder("meddled");
        let target = dir.join("t.csv");
        std::fs::write(&target, b"a\n").unwrap();
        let opened = stamp_of(&target).unwrap();
        let mut source = Meddling {
            target: target.clone(),
            bytes: b"a\n".to_vec(),
        };
        let failure = save(
            &target,
            (&whole(2), TextEncoding::Utf8, SaveTarget::Existing(opened)),
            &mut source,
            &RenameReplacing,
        );
        assert_eq!(failure, Err(SaveFailure::ChangedOutside));
        assert_eq!(std::fs::read(&target).unwrap(), b"changed while saving\n");
        assert!(leftovers(&dir).is_empty());
    }

    struct DuringWait;

    impl Replacing for DuringWait {
        type Location = Path;

        fn replace(&self, _: &Path, _: &Path) -> Result<(), ReplaceFailure> {
            Err(ReplaceFailure::Locked)
        }

        fn replace_with_retry_check(
            &self,
            _: &Path,
            target: &Path,
            unchanged: &dyn Fn() -> bool,
        ) -> Result<(), ReplaceFailure> {
            if !unchanged() {
                return Err(ReplaceFailure::Other);
            }
            std::fs::write(target, b"another writer").map_err(|_error| ReplaceFailure::Other)?;
            if unchanged() {
                return Err(ReplaceFailure::Other);
            }
            Err(ReplaceFailure::ChangedOutside)
        }
    }

    /// 自動再試行の照会は、待ち時間に入る前の印と比べる。失敗時の一時ファイルを保つ。
    #[test]
    fn a_retry_checks_the_original_target_stamp_after_waiting() {
        let dir = folder("during-wait");
        let target = dir.join("t.csv");
        std::fs::write(&target, b"old").unwrap();
        let mut plan = SavePlan::empty();
        plan.text("new");
        let result = save(
            &target,
            (
                &plan,
                TextEncoding::Utf8,
                SaveTarget::Existing(stamp_of(&target).unwrap()),
            ),
            &mut Bytes(Vec::new()),
            &DuringWait,
        );
        let Err(SaveFailure::Replace {
            failure: ReplaceFailure::ChangedOutside,
            temporary,
        }) = result
        else {
            panic!("{result:?}");
        };
        assert_eq!(std::fs::read(&target).unwrap(), b"another writer");
        assert_eq!(std::fs::read(&temporary).unwrap(), b"new");
        discard(&temporary);
    }

    /// 起こされた回数を数える口。
    struct Counting(std::sync::atomic::AtomicUsize);

    impl nene_ledger_application::wakeup::Wakeup for Counting {
        fn wake(&self) {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
    }

    #[test]
    fn a_save_job_writes_in_the_background_and_wakes_the_window() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let dir = folder("job");
        let target = dir.join("t.csv");
        std::fs::write(&target, b"a,b\n").unwrap();
        let mut plan = SavePlan::empty();
        plan.copy(0, 2);
        plan.text("x\n");
        let wakeup = Arc::new(Counting(AtomicUsize::new(0)));
        let shared: Arc<dyn nene_ledger_application::wakeup::Wakeup> = wakeup.clone();
        let job = nene_ledger_store::save_job::SaveJob::spawn(
            target.clone(),
            (
                plan,
                TextEncoding::Utf8,
                SaveTarget::Existing(stamp_of(&target).unwrap()),
            ),
            (Bytes(b"a,b\n".to_vec()), RenameReplacing),
            shared,
        )
        .unwrap();
        assert_eq!(
            job.wait().map(|output| output.stamp()),
            stamp_of(&target).map_err(SaveFailure::Target)
        );
        assert_eq!(std::fs::read(&target).unwrap(), b"a,x\n");
        assert_eq!(wakeup.0.load(Ordering::SeqCst), 1);
        assert!(leftovers(&dir).is_empty());
    }

    #[test]
    fn a_failed_save_job_reports_the_failure_once() {
        use std::sync::Arc;
        use std::sync::atomic::AtomicUsize;
        let dir = folder("job-failed");
        let target = dir.join("t.csv");
        std::fs::write(&target, b"a\n").unwrap();
        let opened = stamp_of(&target).unwrap();
        std::fs::write(&target, b"changed\n").unwrap();
        let mut plan = SavePlan::empty();
        plan.text("x\n");
        let mut job = nene_ledger_store::save_job::SaveJob::spawn(
            target.clone(),
            (plan, TextEncoding::Utf8, SaveTarget::Existing(opened)),
            (Bytes(Vec::new()), RenameReplacing),
            Arc::new(Counting(AtomicUsize::new(0))),
        )
        .unwrap();
        let outcome = loop {
            if let Some(outcome) = job.take_result() {
                break outcome;
            }
            std::thread::yield_now();
        };
        assert_eq!(outcome, Err(SaveFailure::ChangedOutside));
        assert_eq!(job.take_result(), None);
        assert_eq!(std::fs::read(&target).unwrap(), b"changed\n");
    }

    /// まだ無いファイルは、置き換えずに作る。元にした原本は変えない（名前を付けて保存・ADR 0028 の決定 5 と強制の 2 つ目）。
    #[test]
    fn saving_as_a_new_file_creates_it_and_leaves_the_original_alone() {
        let dir = folder("absent");
        let original = b"\xEF\xBB\xBFid,name\r\n1,a\r\n".to_vec();
        let source_path = dir.join("source.csv");
        std::fs::write(&source_path, &original).unwrap();
        let target = dir.join("copy.csv");
        let mut plan = whole(original.len());
        plan.text("2,b\r\n");
        save(
            &target,
            (&plan, TextEncoding::Utf8WithBom, SaveTarget::Absent),
            &mut Bytes(original.clone()),
            &Refusing(ReplaceFailure::Other),
        )
        .unwrap();
        let mut expected = original.clone();
        expected.extend_from_slice(b"2,b\r\n");
        assert_eq!(std::fs::read(&target).unwrap(), expected);
        assert_eq!(std::fs::read(&source_path).unwrap(), original);
        assert!(leftovers(&dir).is_empty());
    }

    /// 空きを答える置き換え（置き換えは普通に行う）。
    struct Roomy(u64);

    impl Replacing for Roomy {
        type Location = Path;

        fn replace(&self, replacement: &Path, target: &Path) -> Result<(), ReplaceFailure> {
            RenameReplacing.replace(replacement, target)
        }

        fn free_space(&self, _: &Path) -> Option<u64> {
            Some(self.0)
        }
    }

    /// 保存先の空きが原本の大きさより少なければ、書き始めない：原本はそのまま・一時ファイルも作らない。足りれば
    /// 普通に保存する（SAVE-02・ADR 0025 の決定 2・GitHub Issue #515）。
    #[test]
    fn a_volume_without_room_is_refused_before_anything_is_written() {
        let dir = folder("space");
        let target = dir.join("t.csv");
        let original = b"id,name\r\n1,a\r\n".to_vec();
        std::fs::write(&target, &original).unwrap();
        let mut plan = whole(original.len());
        plan.text("2,b\r\n");
        let length = u64::try_from(original.len()).unwrap();
        let saved_with = |free: u64| {
            save(
                &target,
                (
                    &plan,
                    TextEncoding::Utf8,
                    SaveTarget::Existing(stamp_of(&target).unwrap()),
                ),
                &mut Bytes(original.clone()),
                &Roomy(free),
            )
        };
        assert_eq!(
            saved_with(length - 1),
            Err(SaveFailure::NoSpace {
                needed: length,
                free: length - 1
            })
        );
        assert_eq!(std::fs::read(&target).unwrap(), original);
        assert!(leftovers(&dir).is_empty());
        saved_with(length).unwrap();
        assert_eq!(std::fs::read(&target).unwrap().len(), original.len() + 5);
    }

    /// 名前を付けて保存でも、原本の大きさが分かれば、保存先の空きを先に確かめる。
    #[test]
    fn saving_as_checks_the_room_when_the_source_tells_its_size() {
        struct Sized(Vec<u8>);
        impl SourceBytes for Sized {
            type Failure = ErrorKind;

            fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> Result<usize, ErrorKind> {
                Bytes(self.0.clone()).read_at(offset, buffer)
            }

            fn size(&self) -> Option<u64> {
                u64::try_from(self.0.len()).ok()
            }
        }
        let dir = folder("space-as");
        let target = dir.join("copy.csv");
        let original = b"id\r\n1\r\n".to_vec();
        let plan = whole(original.len());
        let refused = save(
            &target,
            (&plan, TextEncoding::Utf8, SaveTarget::Absent),
            &mut Sized(original.clone()),
            &Roomy(3),
        );
        assert_eq!(refused, Err(SaveFailure::NoSpace { needed: 7, free: 3 }));
        assert!(!target.exists());
        assert!(leftovers(&dir).is_empty());
    }

    /// 既にあるファイルへ書くときも、要る量は原本の大きさで見積もる（上書きされる側が大きくても、小さな表は書ける・
    /// GitHub Issue #526）。
    #[test]
    fn the_needed_room_is_the_size_of_what_is_written_not_of_the_file_replaced() {
        struct Small(Vec<u8>);
        impl SourceBytes for Small {
            type Failure = ErrorKind;

            fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> Result<usize, ErrorKind> {
                Bytes(self.0.clone()).read_at(offset, buffer)
            }

            fn size(&self) -> Option<u64> {
                u64::try_from(self.0.len()).ok()
            }
        }
        let dir = folder("space-over");
        let target = dir.join("big.csv");
        std::fs::write(&target, vec![b'x'; 100]).unwrap();
        let original = b"id\r\n1\r\n".to_vec();
        let plan = whole(original.len());
        save(
            &target,
            (
                &plan,
                TextEncoding::Utf8,
                SaveTarget::Existing(stamp_of(&target).unwrap()),
            ),
            &mut Small(original.clone()),
            &Roomy(50),
        )
        .unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), original);
    }

    /// まだ無いはずのファイルができていれば、書かない（上書きの確認を飛ばさない）。
    #[test]
    fn saving_as_a_new_file_refuses_a_file_that_appeared() {
        let dir = folder("appeared");
        let target = dir.join("t.csv");
        std::fs::write(&target, b"theirs").unwrap();
        let refused = save(
            &target,
            (&whole(2), TextEncoding::Utf8, SaveTarget::Absent),
            &mut Bytes(b"ab".to_vec()),
            &RenameReplacing,
        );
        assert_eq!(refused, Err(SaveFailure::ChangedOutside));
        assert_eq!(std::fs::read(&target).unwrap(), b"theirs");
        assert!(leftovers(&dir).is_empty());
        // 無いフォルダには作れない。
        let missing = save(
            &dir.join("no-such-folder").join("t.csv"),
            (&whole(2), TextEncoding::Utf8, SaveTarget::Absent),
            &mut Bytes(b"ab".to_vec()),
            &RenameReplacing,
        );
        assert_eq!(missing, Err(SaveFailure::Target(ErrorKind::NotFound)));
    }

    /// 書いている間に原本が外から変わったら、名前を付けて保存は書かない（GitHub Issue #126）。
    struct ChangedSource(Bytes);

    impl SourceBytes for ChangedSource {
        type Failure = ErrorKind;

        fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> Result<usize, ErrorKind> {
            self.0.read_at(offset, buffer)
        }

        fn unchanged(&mut self) -> bool {
            false
        }
    }

    #[test]
    fn a_source_changed_while_writing_writes_nothing() {
        let dir = folder("source-changed");
        let absent = dir.join("new.csv");
        let refused = save(
            &absent,
            (&whole(2), TextEncoding::Utf8, SaveTarget::Absent),
            &mut ChangedSource(Bytes(b"ab".to_vec())),
            &RenameReplacing,
        );
        assert_eq!(refused, Err(SaveFailure::ChangedOutside));
        assert!(!absent.exists());
        let existing = dir.join("other.csv");
        std::fs::write(&existing, b"theirs").unwrap();
        let kept = save(
            &existing,
            (
                &whole(2),
                TextEncoding::Utf8,
                SaveTarget::Existing(stamp_of(&existing).unwrap()),
            ),
            &mut ChangedSource(Bytes(b"ab".to_vec())),
            &RenameReplacing,
        );
        assert_eq!(kept, Err(SaveFailure::ChangedOutside));
        assert_eq!(std::fs::read(&existing).unwrap(), b"theirs");
        assert!(leftovers(&dir).is_empty());
    }

    /// 計画を記憶に持たずに書く経路は、小さな写す区間がばらばらに続いても（列を足し消しした表の形）、記憶に持つ計画と
    /// 同じバイト列を書く（GitHub Issue #130）。
    #[test]
    fn a_streamed_plan_writes_the_same_bytes_as_a_stored_one() {
        let dir = folder("streamed");
        let original: Vec<u8> = (0..3_000_000_u32)
            .map(|n| b"abcdefgh,\n"[usize::try_from(n % 10).unwrap()])
            .collect();
        let target = dir.join("t.csv");
        std::fs::write(&target, &original).unwrap();
        // 3 バイトずつ写し、間に区切りを足す（塊の境目もまたぐ）。最後に 1 つ前へ戻って写す。
        let mut plan = SavePlan::empty();
        let mut offset = 0_u64;
        while offset + 3 <= 2_500_000 {
            plan.copy(offset, 3);
            plan.text(";");
            offset += 7;
        }
        plan.copy(10, 5);
        let stored = dir.join("stored.csv");
        std::fs::write(&stored, b"").unwrap();
        save(
            &stored,
            (
                &plan,
                TextEncoding::Utf8,
                SaveTarget::Existing(stamp_of(&stored).unwrap()),
            ),
            &mut Bytes(original.clone()),
            &RenameReplacing,
        )
        .unwrap();
        save_streamed(
            &target,
            (
                TextEncoding::Utf8,
                SaveTarget::Existing(stamp_of(&target).unwrap()),
            ),
            (&mut Bytes(original.clone()), &RenameReplacing),
            |sink: &mut dyn PlanSink| {
                plan.replay(sink);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(
            std::fs::read(&target).unwrap(),
            std::fs::read(&stored).unwrap()
        );
        assert!(leftovers(&dir).is_empty());
    }

    /// 計画を作れなかった・原本が短かった・表せない字は、何も置き換えず一時ファイルを残さない。
    #[test]
    fn a_failing_stream_replaces_nothing() {
        let dir = folder("streamed-failures");
        let target = dir.join("t.csv");
        std::fs::write(&target, b"keep").unwrap();
        let stamp = || SaveTarget::Existing(stamp_of(&target).unwrap());
        let unplannable = save_streamed(
            &target,
            (TextEncoding::Utf8, stamp()),
            (&mut Bytes(b"keep".to_vec()), &RenameReplacing),
            |sink: &mut dyn PlanSink| {
                sink.text("partial");
                Err(SaveFailure::Unplannable(String::from("TooLong(3)")))
            },
        );
        assert_eq!(
            unplannable,
            Err(SaveFailure::Unplannable(String::from("TooLong(3)")))
        );
        let shrank = save_streamed(
            &target,
            (TextEncoding::Utf8, stamp()),
            (&mut Bytes(b"ke".to_vec()), &RenameReplacing),
            |sink: &mut dyn PlanSink| {
                sink.copy(0, 4);
                Ok(())
            },
        );
        assert_eq!(shrank, Err(SaveFailure::SourceShrank));
        let unrepresentable = save_streamed(
            &target,
            (TextEncoding::ShiftJis, stamp()),
            (&mut Bytes(Vec::new()), &RenameReplacing),
            |sink: &mut dyn PlanSink| {
                sink.text("a");
                sink.text("😀");
                assert!(sink.stopped());
                Err(SaveFailure::Unplannable(String::from("Stopped")))
            },
        );
        assert_eq!(
            unrepresentable,
            Err(SaveFailure::Unrepresentable(String::from("😀")))
        );
        assert_eq!(std::fs::read(&target).unwrap(), b"keep");
        assert!(leftovers(&dir).is_empty());
    }

    /// 起こさない口（テスト）。
    struct Quiet;

    impl nene_ledger_application::wakeup::Wakeup for Quiet {
        fn wake(&self) {}
    }

    /// 書いている途中で保存をやめると、何も置き換えず一時ファイルを残さない（SAVE-02・ADR 0025 の施主の判断 4）。
    #[test]
    fn a_cancelled_save_job_leaves_the_file_alone() {
        use nene_ledger_store::save_job::SaveJob;
        use std::sync::Arc;
        let dir = folder("cancelled");
        let target = dir.join("t.csv");
        std::fs::write(&target, b"keep").unwrap();
        let (started, wait) = std::sync::mpsc::channel::<()>();
        let job = SaveJob::spawn_streamed(
            target.clone(),
            (
                TextEncoding::Utf8,
                SaveTarget::Existing(stamp_of(&target).unwrap()),
            ),
            (
                Bytes(Vec::new()),
                RenameReplacing,
                move |sink: &mut dyn PlanSink, stopped: &dyn Fn() -> bool| {
                    started.send(()).unwrap();
                    // 止められるまで書き続ける（止められなければ 10 秒で終える）。
                    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
                    while !stopped() && std::time::Instant::now() < deadline {
                        sink.text("row,row,row\n");
                    }
                    Ok(nene_ledger_core::cell_edits::CellEdits::empty())
                },
            ),
            Arc::new(Quiet),
        )
        .unwrap();
        wait.recv().unwrap();
        while job.written() == 0 {
            std::thread::yield_now();
        }
        job.cancel();
        assert_eq!(job.wait(), Err(SaveFailure::Cancelled));
        assert_eq!(std::fs::read(&target).unwrap(), b"keep");
        assert!(leftovers(&dir).is_empty());
    }
    /// 別名保存で、同期後に原本を再確認している間に別のアプリが保存先に書く。
    struct ChangedDestination(PathBuf);

    impl SourceBytes for ChangedDestination {
        type Failure = ErrorKind;

        fn read_at(&mut self, _: u64, _: &mut [u8]) -> Result<usize, ErrorKind> {
            Ok(0)
        }

        fn unchanged(&mut self) -> bool {
            std::fs::write(&self.0, b"written by another application").unwrap();
            true
        }
    }

    fn keep_concurrent_write(name: &str, existing: bool) {
        let dir = folder(name);
        let target = dir.join("t.csv");
        let expected = if existing {
            std::fs::write(&target, b"initial").unwrap();
            SaveTarget::Existing(stamp_of(&target).unwrap())
        } else {
            SaveTarget::Absent
        };
        let mut plan = SavePlan::empty();
        plan.text("ours");
        let result = save(
            &target,
            (&plan, TextEncoding::Utf8, expected),
            &mut ChangedDestination(target.clone()),
            &RenameReplacing,
        );
        assert_eq!(result, Err(SaveFailure::ChangedOutside));
        assert_eq!(
            std::fs::read(&target).unwrap(),
            b"written by another application"
        );
        assert!(leftovers(&dir).is_empty());
    }

    #[test]
    fn destination_changed_during_source_check_is_preserved() {
        keep_concurrent_write("destination-changed", true);
    }

    #[test]
    fn destination_created_during_source_check_is_preserved() {
        keep_concurrent_write("destination-created", false);
    }

    // 同じ試験を子プロセスとして呼ぶ。書き換えるのはこの試験が作った専用フォルダーの原本だけ。
    const CHILD_ACTION: &str = "NENE_LEDGER_TEST_1401";
    const EXTERNAL: &[u8] = b"id,name\n9,external\n";

    fn change_from_child(action: &str) {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "saving::outside_process_preserves_concurrent_changes",
            ])
            .env(CHILD_ACTION, action)
            .status()
            .unwrap();
        assert!(status.success());
    }

    fn external_write(action: &str) {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("store-outside-process");
        let target = dir.join("t.csv");
        assert_eq!(std::fs::read(&target).unwrap(), b"id,name\n1,old\n");
        match action {
            "write" => std::fs::write(target, EXTERNAL).unwrap(),
            "replace" => {
                let incoming = dir.join("incoming.csv");
                std::fs::write(&incoming, EXTERNAL).unwrap();
                std::fs::rename(incoming, target).unwrap();
            }
            "remove" => std::fs::remove_file(target).unwrap(),
            _ => panic!("unknown test action"),
        }
    }

    struct OutsideWriter(Option<&'static str>);

    impl SourceBytes for OutsideWriter {
        type Failure = ErrorKind;

        fn read_at(&mut self, _: u64, _: &mut [u8]) -> Result<usize, ErrorKind> {
            Err(ErrorKind::InvalidInput)
        }

        fn unchanged(&mut self) -> bool {
            if let Some(action) = self.0.take() {
                change_from_child(action);
            }
            true
        }
    }

    fn verify_external_change(action: &'static str, during_write: bool) {
        let dir = folder("outside-process");
        let target = dir.join("t.csv");
        std::fs::write(&target, b"id,name\n1,old\n").unwrap();
        let expected = SaveTarget::Existing(stamp_of(&target).unwrap());
        let mut plan = SavePlan::empty();
        plan.text("id,name\n1,edited\n");
        if !during_write {
            change_from_child(action);
        }
        let mut writer = OutsideWriter(during_write.then_some(action));
        let result = save(
            &target,
            (&plan, TextEncoding::Utf8, expected),
            &mut writer,
            &RenameReplacing,
        );
        if action == "remove" {
            assert_eq!(result, Err(SaveFailure::Target(ErrorKind::NotFound)));
            assert!(!target.exists());
        } else {
            assert_eq!(result, Err(SaveFailure::ChangedOutside));
            assert_eq!(std::fs::read(target).unwrap(), EXTERNAL);
        }
        assert!(leftovers(&dir).is_empty());
    }

    #[test]
    fn outside_process_preserves_concurrent_changes() {
        if let Ok(action) = std::env::var(CHILD_ACTION) {
            external_write(&action);
            return;
        }
        for action in ["write", "replace", "remove"] {
            // 上書き先の確認後と、一時ファイルの書き込み後（置換前の最終確認の直前）。
            verify_external_change(action, false);
            verify_external_change(action, true);
        }
    }

    struct PausedRead {
        entered: std::sync::mpsc::Sender<()>,
        resume: std::sync::mpsc::Receiver<()>,
        first: Option<Result<usize, ErrorKind>>,
    }

    impl SourceBytes for PausedRead {
        type Failure = ErrorKind;

        fn read_at(&mut self, _: u64, buffer: &mut [u8]) -> Result<usize, ErrorKind> {
            let Some(result) = self.first.take() else {
                return Err(ErrorKind::PermissionDenied);
            };
            self.entered
                .send(())
                .map_err(|_closed| ErrorKind::BrokenPipe)?;
            self.resume
                .recv_timeout(std::time::Duration::from_secs(5))
                .map_err(|failure| match failure {
                    std::sync::mpsc::RecvTimeoutError::Timeout => ErrorKind::TimedOut,
                    std::sync::mpsc::RecvTimeoutError::Disconnected => ErrorKind::BrokenPipe,
                })?;
            buffer[0] = b'x';
            result
        }
    }

    fn cancel_during_read(name: &str, first: Result<usize, ErrorKind>, expected: SaveFailure) {
        use nene_ledger_store::save_job::SaveJob;
        use std::sync::{Arc, mpsc};

        let dir = folder(name);
        let target = dir.join("t.csv");
        std::fs::write(&target, b"keep").unwrap();
        let opened = SaveTarget::Existing(stamp_of(&target).unwrap());
        let (entered, wait) = mpsc::channel();
        let (release, resume) = mpsc::channel();
        let source = PausedRead {
            entered,
            resume,
            first: Some(first),
        };
        let mut plan = SavePlan::empty();
        plan.copy(0, 4);
        let job = SaveJob::spawn(
            target.clone(),
            (plan, TextEncoding::Utf8, opened),
            (source, RenameReplacing),
            Arc::new(Quiet),
        )
        .unwrap();
        wait.recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
        job.cancel();
        release.send(()).unwrap();
        assert_eq!(job.wait(), Err(expected));
        assert_eq!(std::fs::read(&target).unwrap(), b"keep");
        assert!(leftovers(&dir).is_empty());
    }

    #[test]
    fn cancelled_refill_does_not_retry_interrupted() {
        cancel_during_read(
            "cancel-interrupted",
            Err(ErrorKind::Interrupted),
            SaveFailure::Cancelled,
        );
    }

    #[test]
    fn cancelled_refill_does_not_request_the_next_byte() {
        cancel_during_read("cancel-short", Ok(1), SaveFailure::Cancelled);
    }

    #[test]
    fn cancelled_refill_preserves_the_first_io_error() {
        cancel_during_read(
            "cancel-error",
            Err(ErrorKind::InvalidData),
            SaveFailure::Read(ErrorKind::InvalidData),
        );
    }

    struct Rechecking {
        entered: std::sync::mpsc::Sender<()>,
        resume: std::sync::mpsc::Receiver<()>,
    }

    impl SourceBytes for Rechecking {
        type Failure = ErrorKind;

        fn read_at(&mut self, _: u64, _: &mut [u8]) -> Result<usize, ErrorKind> {
            Ok(0)
        }

        fn unchanged(&mut self) -> bool {
            self.entered.send(()).unwrap();
            self.resume
                .recv_timeout(std::time::Duration::from_secs(5))
                .unwrap();
            true
        }
    }

    fn cancel_at_recheck(name: &str, existing: bool, planned: bool) {
        use nene_ledger_store::save_job::SaveJob;
        use std::sync::{Arc, mpsc};

        let dir = folder(name);
        let target = dir.join("t.csv");
        let expected = if existing {
            std::fs::write(&target, b"keep").unwrap();
            SaveTarget::Existing(stamp_of(&target).unwrap())
        } else {
            SaveTarget::Absent
        };
        let (entered, wait) = mpsc::channel();
        let (release, resume) = mpsc::channel();
        let source = Rechecking { entered, resume };
        let job = if planned {
            let mut plan = SavePlan::empty();
            plan.text("new");
            SaveJob::spawn(
                target.clone(),
                (plan, TextEncoding::Utf8, expected),
                (source, RenameReplacing),
                Arc::new(Quiet),
            )
        } else {
            SaveJob::spawn_streamed(
                target.clone(),
                (TextEncoding::Utf8, expected),
                (
                    source,
                    RenameReplacing,
                    |sink: &mut dyn PlanSink, _: &dyn Fn() -> bool| {
                        sink.text("new");
                        Ok(nene_ledger_core::cell_edits::CellEdits::empty())
                    },
                ),
                Arc::new(Quiet),
            )
        }
        .unwrap();
        wait.recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
        job.cancel();
        release.send(()).unwrap();
        assert_eq!(job.wait(), Err(SaveFailure::Cancelled));
        if existing {
            assert_eq!(std::fs::read(&target).unwrap(), b"keep");
        } else {
            assert!(!target.exists());
        }
        assert!(leftovers(&dir).is_empty());
    }

    #[test]
    fn cancel_before_replacement_preserves_the_target() {
        cancel_at_recheck("cancel-existing", true, false);
    }

    #[test]
    fn cancel_before_creation_leaves_the_target_absent() {
        cancel_at_recheck("cancel-absent", false, false);
    }

    #[test]
    fn cancel_before_a_planned_replacement_preserves_the_target() {
        cancel_at_recheck("cancel-plan", true, true);
    }

    /// 置き換え済みで、結果を返す前に中止要求が届いたときは、保存の成功を返す。
    #[test]
    fn cancel_after_replacement_does_not_hide_a_committed_save() {
        use nene_ledger_store::save_job::SaveJob;
        use std::sync::{Arc, mpsc};

        struct Committed(mpsc::Sender<()>, mpsc::Receiver<()>);

        impl Replacing for Committed {
            type Location = Path;

            fn replace(&self, temporary: &Path, target: &Path) -> Result<(), ReplaceFailure> {
                RenameReplacing.replace(temporary, target)?;
                self.0
                    .send(())
                    .map_err(|_channel_error| ReplaceFailure::Other)?;
                self.1
                    .recv_timeout(std::time::Duration::from_secs(5))
                    .map_err(|_channel_error| ReplaceFailure::Other)?;
                Ok(())
            }
        }

        let dir = folder("cancel-committed");
        let target = dir.join("t.csv");
        std::fs::write(&target, b"old").unwrap();
        let expected = SaveTarget::Existing(stamp_of(&target).unwrap());
        let (done, wait) = mpsc::channel();
        let (release, resume) = mpsc::channel();
        let mut plan = SavePlan::empty();
        plan.text("new");
        let job = SaveJob::spawn(
            target.clone(),
            (plan, TextEncoding::Utf8, expected),
            (Bytes(Vec::new()), Committed(done, resume)),
            Arc::new(Quiet),
        )
        .unwrap();
        wait.recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
        job.cancel();
        release.send(()).unwrap();
        assert_eq!(job.wait().unwrap().stamp(), stamp_of(&target).unwrap());
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        assert!(leftovers(&dir).is_empty());
    }

    type PreparedProducer = fn(
        &mut dyn PlanSink,
        &dyn Fn() -> bool,
    ) -> Result<nene_ledger_core::cell_edits::CellEdits, SaveFailure>;

    #[test]
    fn background_inspection_rejects_before_target_validation_or_temporary_creation() {
        use nene_ledger_store::save_job::SaveJob;
        let dir = folder("inspection-before-target");
        let target = dir.join("missing-parent").join("target.csv");
        for failure in [
            SaveFailure::Unrepresentable(String::from("😀")),
            SaveFailure::RoundtripCells {
                count: 1,
                row: 0,
                column: 0,
            },
        ] {
            let expected = failure.clone();
            let prepare =
                move |_stopped: &dyn Fn() -> bool| -> Result<PreparedProducer, SaveFailure> {
                    Err(failure)
                };
            let job = SaveJob::spawn_prepared(
                target.clone(),
                (TextEncoding::ShiftJis, SaveTarget::Absent),
                (Bytes(Vec::new()), RenameReplacing, prepare),
                std::sync::Arc::new(Quiet),
            )
            .unwrap();
            assert_eq!(job.wait().unwrap_err(), expected);
            assert!(!target.parent().unwrap().exists());
            assert!(leftovers(&dir).is_empty());
        }
    }

    #[test]
    fn cancellation_during_background_inspection_suppresses_a_late_warning() {
        use nene_ledger_store::save_job::SaveJob;
        let dir = folder("inspection-cancel");
        let target = dir.join("missing-parent").join("target.csv");
        let (ready, entered) = std::sync::mpsc::channel();
        let prepare = move |stopped: &dyn Fn() -> bool| -> Result<PreparedProducer, SaveFailure> {
            ready.send(()).unwrap();
            while !stopped() {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            Err(SaveFailure::RoundtripCells {
                count: 1,
                row: 0,
                column: 0,
            })
        };
        let job = SaveJob::spawn_prepared(
            target.clone(),
            (TextEncoding::ShiftJis, SaveTarget::Absent),
            (Bytes(Vec::new()), RenameReplacing, prepare),
            std::sync::Arc::new(Quiet),
        )
        .unwrap();
        entered
            .recv_timeout(std::time::Duration::from_secs(2))
            .unwrap();
        job.cancel();
        assert_eq!(job.wait().unwrap_err(), SaveFailure::Cancelled);
        assert!(!target.parent().unwrap().exists());
        assert!(leftovers(&dir).is_empty());
    }
}
