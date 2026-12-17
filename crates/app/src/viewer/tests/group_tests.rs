//! 複数の列でまとめて集計する段（`:group`・ADR 0055 の決定 2）を、命令から箱・明細・戻り・書き出しまで通して確かめる。

#[cfg(test)]
mod cases {
    use super::super::*;
    use crate::group_task::GroupTask;
    use nene_ledger_application::cursor_step::CursorStep;
    use nene_ledger_application::group_page::word;
    use nene_ledger_application::group_tally::GroupTally;
    use nene_ledger_application::run_comparison::wrapped;
    use nene_ledger_core::group_key::GroupKey;
    use nene_ledger_core::language::Language;
    use nene_ledger_core::palette_group_word::PaletteGroupWord;

    /// 取引先＋月＋税区分の表。空欄・日付と読めない値・短い行（セルが無い）を含む。
    const TRADES: &str = "取引先,日付,税区分,金額\nA,2026-01-05,課税,1000\nA,2026/01/20,課税,2000\nB,2026-02-01,非課税,500\nA,2026-01-31,課税,\nB,不明,非課税,300\n,2026-02-03,課税,100\nC,2026-02-04\n";

    /// 取引先の命令。
    const TRADE_GROUPS: &str = ":group by 1, 2 month, 3; sum 4";

    fn language() -> Language {
        Preferences::load(None).0.language()
    }

    fn group_word(shape: PaletteGroupWord, arguments: &[&str]) -> String {
        word(language(), shape, arguments)
    }

    /// 裏の仕事を待って、箱の行を返す。
    fn group_lines(viewer: &mut Viewer) -> Vec<String> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while viewer.group.as_ref().is_some_and(GroupTask::running) {
            viewer.refresh(window());
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        viewer
            .palette
            .as_ref()
            .map(|open| open.state().preview().to_vec())
            .unwrap_or_default()
    }

    /// 欄に `typed` を打って Enter。
    fn group_command(viewer: &mut Viewer, typed: &str) -> Vec<String> {
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(typed, window());
        viewer.intent(Intent::Confirm, window());
        group_lines(viewer)
    }

    fn step(viewer: &mut Viewer, step: CursorStep) {
        let mode = SelectionMode::Collapse;
        viewer.intent(Intent::Move { step, mode }, window());
    }

    /// 選んでいる項目の番目。
    fn entry(viewer: &Viewer) -> Option<usize> {
        viewer
            .palette
            .as_ref()
            .and_then(|open| open.state().entry())
    }

    /// 箱の `at` 番目の項目を選んで Enter。
    fn choose(viewer: &mut Viewer, at: usize) -> Vec<String> {
        step(viewer, CursorStep::Top);
        for _ in 0..at {
            step(viewer, CursorStep::Down);
        }
        assert_eq!(entry(viewer), Some(at));
        viewer.intent(Intent::Confirm, window());
        group_lines(viewer)
    }

    fn tally(viewer: &Viewer) -> GroupTally {
        viewer.group.as_ref().unwrap().tally().unwrap().clone()
    }

    /// 今の表示（明細）を同じ命令で数え直した集計。
    fn recounted(viewer: &Viewer, typed: &str) -> GroupTally {
        let table = (&viewer.document, &viewer.reader);
        let mut task = GroupTask::start(table, (typed, language())).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while task.poll(viewer.document.content_revision()).is_none() {
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        task.tally().unwrap().clone()
    }

    fn trades(name: &str) -> (Viewer, PathBuf) {
        let path = fixture(name, TRADES.as_bytes());
        (checked_split_viewer(&path, TextEncoding::Utf8), path)
    }

    fn value(text: &str) -> GroupKey {
        GroupKey::Value(String::from(text))
    }

    #[test]
    fn group_lists_each_group_with_scope_words_and_moves_by_group() {
        let (mut viewer, path) = trades("group-list");
        let lines = group_command(&mut viewer, TRADE_GROUPS);
        let scope = group_word(PaletteGroupWord::ScopeAll, &[]);
        assert_eq!(
            lines.first(),
            wrapped(&group_word(
                PaletteGroupWord::Scope,
                &[&scope, "7", "7", "5"]
            ))
            .first()
        );
        let keys: Vec<Vec<GroupKey>> = tally(&viewer)
            .groups()
            .iter()
            .map(|group| group.keys().to_vec())
            .collect();
        assert_eq!(
            keys,
            [
                vec![value("A"), value("2026-01"), value("課税")],
                vec![value("B"), value("2026-02"), value("非課税")],
                vec![value("B"), GroupKey::Unreadable, value("非課税")],
                vec![GroupKey::Blank, value("2026-02"), value("課税")],
                vec![value("C"), value("2026-02"), GroupKey::Missing],
            ]
        );
        // 空欄・日付と読めない・セルが無いは語で出す。
        let text = lines.join("\n");
        for special in [
            PaletteGroupWord::Blank,
            PaletteGroupWord::Unreadable,
            PaletteGroupWord::Missing,
        ] {
            assert!(text.contains(&group_word(special, &[])), "{text}");
        }
        // 書き出しの項目の次が最初の組。↓ は折った続きの行を飛ばして、次の組へ動く。
        assert_eq!(entry(&viewer), Some(0));
        step(&mut viewer, CursorStep::Down);
        assert_eq!(entry(&viewer), Some(1));
        step(&mut viewer, CursorStep::Down);
        assert_eq!(entry(&viewer), Some(2));
        step(&mut viewer, CursorStep::Up);
        assert_eq!(entry(&viewer), Some(1));
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn each_group_detail_recounts_to_the_same_numbers_and_escape_returns() {
        let (mut viewer, path) = trades("group-detail");
        group_command(&mut viewer, TRADE_GROUPS);
        let counted = tally(&viewer);
        for (index, group) in counted.groups().iter().enumerate() {
            let at = index.saturating_add(1);
            choose(&mut viewer, at);
            assert!(viewer.palette.is_none());
            assert_eq!(
                viewer.document.export_counts().map(|(_, shown)| shown),
                Some(group.rows())
            );
            let again = recounted(&viewer, TRADE_GROUPS);
            assert_eq!(again.groups(), core::slice::from_ref(group), "{index}");
            viewer.intent(Intent::Cancel, window());
            assert_eq!(entry(&viewer), Some(at));
            assert!(!viewer.document.projected());
        }
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_filtered_table_counts_shown_rows_and_returns_to_its_view() {
        let (mut viewer, path) = trades("group-filtered");
        query_table(&mut viewer, ":filter 3 text = 課税; sort 4 num desc");
        step(&mut viewer, CursorStep::Down);
        let (view, position) = (viewer.document.row_view(), viewer.document.pane_position());
        let lines = group_command(&mut viewer, ":group by 1");
        let scope = group_word(PaletteGroupWord::ScopeShown, &[]);
        assert_eq!(
            lines.first(),
            wrapped(&group_word(
                PaletteGroupWord::Scope,
                &[&scope, "4", "7", "2"]
            ))
            .first()
        );
        assert_eq!(tally(&viewer).rows(), 4);
        choose(&mut viewer, 1);
        assert_eq!(
            viewer.document.export_counts().map(|(_, shown)| shown),
            Some(3)
        );
        viewer.intent(Intent::Cancel, window());
        assert_eq!(viewer.document.row_view(), view);
        assert_eq!(viewer.document.pane_position(), position);
        assert_eq!(entry(&viewer), Some(1));
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    /// 並べ替えや絞り込みの表示から開いた明細も、その組の行だけを、表示の順のまま出す。
    #[test]
    fn detail_of_a_sorted_or_filtered_table_shows_the_rows_of_that_group() {
        for shown in [
            ":sort 4 num desc",
            ":filter 3 filled; sort 1 text desc",
            ":filter 3 text = 課税",
        ] {
            let (mut viewer, path) = trades("group-sorted");
            query_table(&mut viewer, shown);
            let before: Vec<u64> = (0..8)
                .filter_map(|line| viewer.document.export_view()?.original(line))
                .collect();
            group_command(&mut viewer, TRADE_GROUPS);
            let counted = tally(&viewer);
            for (index, group) in counted.groups().iter().enumerate() {
                choose(&mut viewer, index.saturating_add(1));
                let again = recounted(&viewer, TRADE_GROUPS);
                assert_eq!(again.groups(), core::slice::from_ref(group), "{shown}");
                let view = viewer.document.export_view().unwrap();
                let rows: Vec<u64> = (0..=group.rows())
                    .filter_map(|line| view.original(line))
                    .collect();
                let kept: Vec<u64> = before
                    .iter()
                    .copied()
                    .filter(|row| rows.contains(row))
                    .collect();
                assert_eq!(rows, kept, "{shown}");
                viewer.intent(Intent::Cancel, window());
            }
            drop(viewer);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn an_edit_in_the_detail_makes_the_counts_out_of_date() {
        let (mut viewer, path) = trades("group-edited");
        group_command(&mut viewer, TRADE_GROUPS);
        choose(&mut viewer, 1);
        viewer.document.apply(Intent::Type('9'), window());
        viewer.document.apply(Intent::Confirm, window());
        assert!(viewer.document.has_unsaved());
        viewer.intent(Intent::Cancel, window());
        let lines = viewer.palette.as_ref().unwrap().state().preview().to_vec();
        assert_eq!(lines, wrapped(&group_word(PaletteGroupWord::Stale, &[])));
        assert_eq!(entry(&viewer), None);
        // Enter で今の表を数え直す。
        viewer.intent(Intent::Confirm, window());
        assert!(group_lines(&mut viewer).len() > 1);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn the_group_file_is_created_after_a_confirm_and_never_replaced() {
        let (mut viewer, path) = trades("group-export");
        let target = path.with_extension("group.csv");
        let name = crate::group_output::shown(&target);
        group_command(&mut viewer, TRADE_GROUPS);
        let confirm = choose(&mut viewer, 0);
        let asked = wrapped(&format!(
            "    {}",
            group_word(PaletteGroupWord::Confirm, &[&name, "5", "5"])
        ));
        assert_eq!(
            confirm.get(2..2_usize.saturating_add(asked.len())),
            Some(asked.as_slice())
        );
        assert!(!target.exists());
        viewer.intent(Intent::Confirm, window());
        let done = group_lines(&mut viewer);
        let wrote = wrapped(&format!(
            "    {}",
            group_word(PaletteGroupWord::Written, &[&name, "5"])
        ));
        assert_eq!(
            done.get(2..2_usize.saturating_add(wrote.len())),
            Some(wrote.as_slice())
        );
        let written = std::fs::read_to_string(&target).unwrap();
        let mut rows = written.strip_prefix('\u{feff}').unwrap().split("\r\n");
        assert_eq!(
            rows.next(),
            Some(
                "scope,target_rows,total_rows,取引先,日付 (month),税区分,key1_kind,key2_kind,key3_kind,group_rows,sum_column,unit,rule,used,zero,blank,blank_zero,unmeasured,not_number,total,average"
            )
        );
        assert_eq!(
            rows.next(),
            Some("all_rows,7,7,A,2026-01,課税,value,value,value,3,金額,,,2,0,1,0,0,0,3000,1500")
        );
        assert!(written.contains("all_rows,7,7,B,,非課税,value,unreadable,value,1,"));
        assert!(
            written.contains(
                "all_rows,7,7,C,2026-02,,value,value,missing,1,金額,,,0,0,1,0,0,0,0,\r\n"
            )
        );
        // もうあるファイルは置き換えない。
        let existing = choose(&mut viewer, 0);
        let refused = wrapped(&format!(
            "    {}",
            group_word(PaletteGroupWord::Exists, &[&name])
        ));
        assert_eq!(
            existing.get(2..2_usize.saturating_add(refused.len())),
            Some(refused.as_slice())
        );
        assert_eq!(std::fs::read_to_string(&target).unwrap(), written);
        drop(viewer);
        std::fs::remove_file(target).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn without_sum_clauses_the_file_has_one_row_per_group() {
        let (mut viewer, path) = trades("group-counts");
        let target = path.with_extension("group.csv");
        group_command(&mut viewer, ":group by 3");
        choose(&mut viewer, 0);
        viewer.intent(Intent::Confirm, window());
        group_lines(&mut viewer);
        let written = std::fs::read_to_string(&target).unwrap();
        assert_eq!(
            written,
            "\u{feff}scope,target_rows,total_rows,税区分,key1_kind,group_rows\r\nall_rows,7,7,課税,value,4\r\nall_rows,7,7,非課税,value,2\r\nall_rows,7,7,,missing,1\r\n"
        );
        drop(viewer);
        std::fs::remove_file(target).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn warehouse_sku_and_lot_keep_leading_zeros_and_convert_units() {
        let text = "倉庫,SKU,ロット,数量,単位\n東京,001,L1,2,箱\n東京,1,L1,5,個\n東京,001,L1,3,個\n大阪,001,L2,1,箱\n";
        let path = fixture("group-stock", text.as_bytes());
        let mut viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        group_command(
            &mut viewer,
            ":group by 1, 2, 3; sum 4 by 5 rate 箱=12 to 個",
        );
        let counted = tally(&viewer);
        let totals: Vec<(Vec<GroupKey>, Vec<String>)> = counted
            .groups()
            .iter()
            .map(|group| {
                let sums = group.sums()[0]
                    .groups()
                    .iter()
                    .map(|(unit, [tally, _])| {
                        format!(
                            "{} {}",
                            tally.total().unwrap().to_plain(),
                            unit.unit().unwrap()
                        )
                    })
                    .collect();
                (group.keys().to_vec(), sums)
            })
            .collect();
        assert_eq!(
            totals,
            [
                (
                    vec![value("東京"), value("001"), value("L1")],
                    vec![String::from("27 個")]
                ),
                (
                    vec![value("東京"), value("1"), value("L1")],
                    vec![String::from("5 個")]
                ),
                (
                    vec![value("大阪"), value("001"), value("L2")],
                    vec![String::from("12 個")]
                ),
            ]
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn experiment_condition_and_day_count_unmeasured_and_blank_apart() {
        let text = "条件,測定日時,値\nA,2026-03-01 09:00,1.25\nA,2026-03-01 15:30,ND\nB,2026-03-01 10:00,2.5\nA,2026-03-02 09:00,\n";
        let path = fixture("group-experiment", text.as_bytes());
        let mut viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        let lines = group_command(
            &mut viewer,
            ":group by 1, 2 day; sum 3 unmeasured ND round 2 half total",
        );
        let counted = tally(&viewer);
        let first = &counted.groups()[0];
        assert_eq!(first.keys(), [value("A"), value("2026-03-01")]);
        let [measured, _] = &first.sums()[0].groups()[0].1;
        assert_eq!((measured.used(), measured.unmeasured()), (1, 1));
        assert_eq!(measured.total().unwrap().to_plain(), "1.25");
        let [empty, _] = &counted.groups()[2].sums()[0].groups()[0].1;
        assert_eq!((empty.used(), empty.blanks()), (0, 1));
        assert!(empty.average().is_none());
        let shown = lines.join(" ");
        assert!(
            shown.contains(&group_word(PaletteGroupWord::NoAverage, &[])),
            "{shown}"
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_cp932_table_groups_by_its_decoded_values() {
        let bytes = nene_ledger_store::encoding::encoded(TRADES, TextEncoding::ShiftJis).unwrap();
        let path = fixture("group-cp932", &bytes);
        let mut viewer = checked_split_viewer(&path, TextEncoding::ShiftJis);
        let lines = group_command(&mut viewer, ":group by 3; sum 4");
        let keys: Vec<GroupKey> = tally(&viewer)
            .groups()
            .iter()
            .flat_map(|group| group.keys().to_vec())
            .collect();
        assert_eq!(keys, [value("課税"), value("非課税"), GroupKey::Missing]);
        assert!(lines.join(" ").contains("非課税"));
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn no_target_rows_says_so_without_entries() {
        let (mut viewer, path) = trades("group-empty");
        query_table(&mut viewer, ":filter 1 text = Z");
        let lines = group_command(&mut viewer, ":group by 1");
        let scope = group_word(PaletteGroupWord::ScopeShown, &[]);
        let mut expected = wrapped(&group_word(
            PaletteGroupWord::Scope,
            &[&scope, "0", "7", "0"],
        ));
        expected.push(group_word(PaletteGroupWord::NoRows, &[]));
        assert_eq!(lines, expected);
        assert_eq!(entry(&viewer), None);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn limits_stop_without_a_partial_result() {
        let mut many = String::from("id,金額,単位\n");
        for row in 0_u32..10_001 {
            many.push_str(&row.to_string());
            many.push_str(",1,u\n");
        }
        let path = fixture("group-many", many.as_bytes());
        let mut viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        let lines = group_command(&mut viewer, ":group by 1");
        let sentence = group_word(PaletteGroupWord::TooManyGroups, &[]);
        assert!(wrapped(&sentence).len() > 1);
        assert_eq!(lines, wrapped(&sentence));
        assert!(viewer.group.as_ref().unwrap().tally().is_none());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
        let mut units = String::from("id,金額,単位\n");
        for unit in 0_u32..21 {
            units.push_str("a,1,u");
            units.push_str(&unit.to_string());
            units.push('\n');
        }
        let units_path = fixture("group-units", units.as_bytes());
        let mut units_viewer = checked_split_viewer(&units_path, TextEncoding::Utf8);
        let refused = group_command(&mut units_viewer, ":group by 1; sum 2 by 3");
        assert_eq!(
            refused,
            wrapped(&group_word(PaletteGroupWord::TooManyUnits, &["金額"]))
        );
        drop(units_viewer);
        std::fs::remove_file(units_path).unwrap();
    }

    #[test]
    fn escape_stops_the_count_and_shows_no_result() {
        let mut text = String::from("id,name\n");
        for row in 0_u32..400_000 {
            text.push_str(&row.to_string());
            text.push_str(",a\n");
        }
        let path = fixture("group-cancel", text.as_bytes());
        let mut viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":group by 2", window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.group.as_ref().unwrap().running());
        // 数えている間は、見た行の数が箱に出る。
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        let mut line = String::new();
        while line.is_empty() || line == "… 0   Esc" {
            assert!(std::time::Instant::now() < deadline);
            viewer.refresh(window());
            line = viewer.palette.as_ref().unwrap().state().preview().concat();
        }
        assert!(line.starts_with("… ") && line.ends_with("   Esc"), "{line}");
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.palette.is_some());
        let cancelled = crate::encoding_inspection::failure_message(
            nene_ledger_store::encoding_check_failure::EncodingCheckFailure::Cancelled,
            language(),
        );
        assert_eq!(group_lines(&mut viewer), [cancelled]);
        assert!(viewer.group.as_ref().unwrap().tally().is_none());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn mistakes_in_the_command_are_refused_with_the_syntax() {
        let (mut viewer, path) = trades("group-refused");
        let lines = group_command(&mut viewer, ":group by 9");
        assert_eq!(
            lines,
            wrapped(&group_word(PaletteGroupWord::NoColumn, &["9", "4"]))
        );
        viewer.intent(Intent::Cancel, window());
        let syntax = group_command(&mut viewer, ":group 1");
        assert_eq!(
            syntax,
            wrapped(&group_word(PaletteGroupWord::Syntax, &["4"]))
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    /// 同じ取引の表の列を「日付・金額・取引先・税区分」に並べ替えた翌月の表（行と値は同じ。短い行も同じ所で切れる）。
    const TRADES_REORDERED: &str = "日付,金額,取引先,税区分\n2026-01-05,1000,A,課税\n2026/01/20,2000,A,課税\n2026-02-01,500,B,非課税\n2026-01-31,,A,課税\n不明,300,B,非課税\n2026-02-03,100,,課税\n2026-02-04,,C\n";

    /// 手順の裏の仕事（件数・当てる途中）が終わるまで待ち、パレットの下の行を返す。
    fn recipe_lines(viewer: &mut Viewer) -> Vec<String> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while viewer
            .procedure_run
            .as_ref()
            .is_some_and(crate::procedure_run::ProcedureRun::running)
            || viewer
                .pending_procedure
                .as_ref()
                .is_some_and(crate::procedure_file::ProcedureFile::counting)
        {
            viewer.refresh(window());
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        viewer
            .palette
            .as_ref()
            .map(|open| open.state().preview().to_vec())
            .unwrap_or_default()
    }

    /// 欄に手順の命令 `typed` を打って Enter を 2 度押す（確かめてから、保存か当てる）。
    fn recipe_twice(viewer: &mut Viewer, typed: &str) -> Vec<String> {
        if viewer.palette.is_some() {
            viewer.intent(Intent::Cancel, window());
        }
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(typed, window());
        viewer.intent(Intent::Confirm, window());
        recipe_lines(viewer);
        viewer.intent(Intent::Confirm, window());
        recipe_lines(viewer)
    }

    /// 箱の書き出しの項目を選び、確認してから `名前.group.csv` を書く。書いたバイト列を返す。
    fn write_group_file(viewer: &mut Viewer, table: &Path) -> Vec<u8> {
        let target = table.with_extension("group.csv");
        choose(viewer, 0);
        viewer.intent(Intent::Confirm, window());
        group_lines(viewer);
        let written = std::fs::read(&target).unwrap();
        std::fs::remove_file(target).unwrap();
        written
    }

    /// 手で絞り込んで数えて書いた `名前.group.csv` と、その手順を保存して列の順の違う翌月の表に当て、欄に入った
    /// `:group` で書いたファイルが、バイト列で同じ（#1467）。
    #[test]
    fn a_saved_group_step_on_reordered_columns_writes_the_same_file() {
        use nene_ledger_application::procedure::Procedure;
        let (mut manual, a) = trades("group-recipe-a");
        let b = fixture("group-recipe-b", TRADES_REORDERED.as_bytes());
        let mut next = checked_split_viewer(&b, TextEncoding::Utf8);
        let recipe = a.with_file_name("group-recipe.nlrecipe");
        drop(std::fs::remove_file(&recipe));
        query_table(&mut manual, ":filter 4 num >= 100");
        group_command(
            &mut manual,
            ":group by 1, 2 month, 3; sum 4 round 0 half total",
        );
        let by_hand = write_group_file(&mut manual, &a);
        recipe_twice(&mut manual, &format!(":recipe-save {}", recipe.display()));
        let saved = std::fs::read_to_string(&recipe).unwrap();
        let step = "step output group by \"取引先\", \"日付\" month, \"税区分\"; sum \"金額\" round 0 half total\n";
        assert!(saved.ends_with(step), "{saved}");
        assert_eq!(Procedure::parse(&saved).unwrap().render(), saved);
        recipe_twice(&mut next, &format!(":recipe-load {}", recipe.display()));
        assert_eq!(
            next.palette.as_ref().unwrap().state().query(),
            ":group by 3, 1 month, 4; sum 2 round 0 half total"
        );
        next.intent(Intent::Confirm, window());
        group_lines(&mut next);
        let by_recipe = write_group_file(&mut next, &b);
        assert_eq!(by_recipe, by_hand);
        let text = String::from_utf8(by_hand).unwrap();
        assert!(text.contains("shown_rows,5,7,A,2026-01,課税,value,value,value,2,金額,,round 0 half total,2,0,0,0,0,0,3000,1500\r\n"), "{text}");
        assert_eq!(std::fs::read(&b).unwrap(), TRADES_REORDERED.as_bytes());
        drop((manual, next));
        for path in [a, b, recipe] {
            std::fs::remove_file(path).unwrap();
        }
    }

    /// 数える途中で Esc を押してやめた `:group` は、手順の出力として保存しない。数え終えたものは保存する（#1482）。
    #[test]
    fn only_a_finished_group_count_becomes_the_saved_output() {
        let (mut viewer, path) = trades("group-output-finished");
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(TRADE_GROUPS, window());
        viewer.intent(Intent::Confirm, window());
        viewer.intent(Intent::Cancel, window());
        group_lines(&mut viewer);
        assert!(
            viewer
                .group
                .as_ref()
                .is_none_or(|task| task.tally().is_none())
        );
        assert_eq!(viewer.last_output, None);
        viewer.palette = None;
        group_command(&mut viewer, TRADE_GROUPS);
        let words = viewer.last_output.as_ref().map(|(words, _)| words.as_str());
        assert_eq!(
            words,
            Some("group by \"取引先\", \"日付\" month, \"税区分\"; sum \"金額\"")
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }
}
