//! 検査の結果を 2 つのファイルに書き出す裏の仕事（ADR 0053）。書く時点の表で数え直し、確認した件数と同じときだけ、
//! 原本の印と全部の保存先が無いことを確かめてから名前を付ける（store の [`save_pair`]）。実行の記録を頼まれていれば、
//! 元のファイルのハッシュを先に求め、2 つのファイルを書いた後に 3 つ目として記録を書く（ADR 0054）。

use crate::check_split_record::SplitRecord;
use crate::encoding_snapshot::EncodingSnapshot;
#[cfg(windows)]
use nene_ledger_adapters_windows::file_replacing::FileReplacing;
use nene_ledger_application::check_split_counts::CheckSplitCounts;
use nene_ledger_application::check_split_form::CheckSplitForm;
use nene_ledger_application::recorded_file::RecordedFile;
use nene_ledger_application::row_query::RowQuery;
use nene_ledger_application::run_record::RunRecord;
use nene_ledger_application::source_bytes::SourceBytes;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_split_word::PaletteSplitWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::plan_sink::PlanSink;
use nene_ledger_core::text_encoding::TextEncoding;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;
use nene_ledger_store::encoding_check_control::EncodingCheckControl;
use nene_ledger_store::encoding_check_failure::EncodingCheckFailure;
use nene_ledger_store::pair_failure::PairFailure;
use nene_ledger_store::pair_saving::{Written, existing, save_pair};
#[cfg(not(windows))]
use nene_ledger_store::rename_replacing::RenameReplacing as FileReplacing;
use nene_ledger_store::save_failure::SaveFailure;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// 裏の仕事の結果。件数と、書いたか（`false` は数えただけか、件数が確認と違って書かなかった）。
pub(crate) type SplitOutcome = (CheckSplitCounts, bool);

/// 書き出しが確かめる原本。区間を写さず、名前を付ける直前に印を確かめる。
struct CheckedOriginal<'a>(&'a EncodingSnapshot);

impl SourceBytes for CheckedOriginal<'_> {
    type Failure = ErrorKind;

    fn read_at(&mut self, _offset: u64, _buffer: &mut [u8]) -> Result<usize, ErrorKind> {
        Err(ErrorKind::InvalidInput)
    }

    fn unchanged(&mut self) -> bool {
        self.0.check_source().is_ok()
    }

    fn size(&self) -> Option<u64> {
        Some(self.0.source_size())
    }
}

/// 確認の画面の件数を数える。どれかの書き出す先 `paths`（正常・要確認）か記録 `record` が既にあれば、そう知らせる。
pub(crate) fn count(
    snapshot: &EncodingSnapshot,
    table: (RowQuery, &CheckSplitForm),
    (paths, record): (&[PathBuf; 2], Option<&SplitRecord>),
    control: &EncodingCheckControl,
) -> Result<SplitOutcome, EncodingCheckFailure> {
    let counts = snapshot.split(table, None, control)?;
    let targets: Vec<&Path> = paths
        .iter()
        .map(PathBuf::as_path)
        .chain(record.map(SplitRecord::path))
        .collect();
    if let Some(path) = existing(&targets) {
        return Err(said(
            snapshot.language(),
            PaletteSplitWord::Exists,
            &[&shown(&path)],
        ));
    }
    Ok((counts, false))
}

/// 書く時点の表で数え直しながら 2 つのファイル `paths`（正常・要確認）を書く。件数が `expected` と違えば何も残さず、
/// 新しい件数を返す。要確認、正常、記録 `record` の順に名前を付ける（ADR 0053 の決定 6・ADR 0054）。
pub(crate) fn write(
    snapshot: &EncodingSnapshot,
    (query, form): (RowQuery, &CheckSplitForm),
    (paths, record, expected): (&[PathBuf; 2], Option<&SplitRecord>, CheckSplitCounts),
    control: &EncodingCheckControl,
) -> Result<SplitOutcome, EncodingCheckFailure> {
    let stopped = || control.stopped();
    let run = record
        .map(|record| record.run(snapshot, &stopped))
        .transpose()?;
    let mut found = None;
    let mut refused = None;
    let mut original = CheckedOriginal(snapshot);
    let [ok, review] = paths;
    let result = save_pair(
        ([review, ok], record.map(SplitRecord::path)),
        [TextEncoding::Utf8WithBom, snapshot.encoding()],
        (&mut original, &FileReplacing),
        (
            |[review_sink, ok_sink]: [&mut dyn PlanSink; 2]| {
                let counted = snapshot.split((query, form), Some([ok_sink, review_sink]), control);
                let same = counted.as_ref().is_ok_and(|counts| *counts == expected);
                match counted {
                    Ok(counts) => found = Some(counts),
                    Err(error) => refused = Some(error),
                }
                if same {
                    Ok(())
                } else {
                    Err(SaveFailure::Unplannable(String::new()))
                }
            },
            |written| record_text(run.as_ref(), (&expected, form), (paths, written)),
            &stopped,
        ),
    );
    match result {
        Ok(()) => Ok((expected, true)),
        Err(PairFailure::Before(SaveFailure::Unplannable(_))) => match (refused, found) {
            (Some(error), _) => Err(error),
            (None, Some(counts)) => Ok((counts, false)),
            (None, None) => Err(EncodingCheckFailure::Cancelled),
        },
        Err(failure) => Err(pair_failure(failure, snapshot.language())),
    }
}

/// 記録の全文。2 つのファイルの名前と、実際に書いた大きさと SHA-256（`written` は名前を付ける順の要確認・正常）。
fn record_text(
    run: Option<&RunRecord>,
    (counts, form): (&CheckSplitCounts, &CheckSplitForm),
    ([ok, review], [review_written, ok_written]): (&[PathBuf; 2], [Written; 2]),
) -> Result<String, SaveFailure> {
    let unwritable = || SaveFailure::Write(ErrorKind::InvalidData);
    let run = run.ok_or_else(unwritable)?;
    let file =
        |path: &Path, (bytes, sha256): Written| RecordedFile::new(shown(path), bytes, sha256);
    let outputs = [file(ok, ok_written), file(review, review_written)];
    run.text((counts, form), [&outputs[0], &outputs[1]])
        .map_err(|_failure| unwritable())
}

/// 名前を付ける前と後の失敗を、それぞれの文にする（ADR 0053 の決定 7・8）。
fn pair_failure(failure: PairFailure, language: Language) -> EncodingCheckFailure {
    match failure {
        PairFailure::Exists(path) => said(language, PaletteSplitWord::Exists, &[&shown(&path)]),
        PairFailure::Incomplete { created, missing } => said(
            language,
            PaletteSplitWord::Incomplete,
            &[&listed(&created, language), &listed(&missing, language)],
        ),
        PairFailure::Before(failure) => before_failure(&failure, language),
    }
}

/// ファイルの名前を並べた文（`a.review.csv、a.ok.csv`）。
fn listed(paths: &[PathBuf], language: Language) -> String {
    let mut names = paths.iter().map(|path| shown(path));
    let first = names.next().unwrap_or_default();
    names.fold(first, |joined, name| {
        sentence(language, PaletteSplitWord::ListJoin, &[&joined, &name])
    })
}

/// 名前を付ける前の失敗（何も残していない）。取り消しは呼ぶ側が自分の文にする。
fn before_failure(failure: &SaveFailure, language: Language) -> EncodingCheckFailure {
    let label = match failure {
        SaveFailure::Cancelled => return EncodingCheckFailure::Cancelled,
        SaveFailure::ChangedOutside | SaveFailure::SourceShrank => PaletteSplitWord::Changed,
        SaveFailure::NoSpace { .. } | SaveFailure::Write(ErrorKind::StorageFull) => {
            PaletteSplitWord::NoSpace
        }
        SaveFailure::Unrepresentable(_)
        | SaveFailure::UnrepresentableCells { .. }
        | SaveFailure::RoundtripCells { .. } => PaletteSplitWord::Unrepresentable,
        SaveFailure::Write(_)
        | SaveFailure::Read(_)
        | SaveFailure::Target(_)
        | SaveFailure::SameAsSource
        | SaveFailure::Blocked(_)
        | SaveFailure::HardLinked(_)
        | SaveFailure::Replace { .. }
        | SaveFailure::Unplannable(_)
        | SaveFailure::Spawn(_)
        | SaveFailure::Panicked => PaletteSplitWord::Unwritable,
    };
    said(language, label, &[])
}

/// 画面に出すファイルの名前。書き出す先は元のファイルと同じフォルダなので、右端で切れる道筋ではなく名前だけを見せる。
pub(crate) fn shown(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// 書き出しの段の文 `label` を `arguments` で埋めた失敗。
pub(crate) fn said(
    language: Language,
    label: PaletteSplitWord,
    arguments: &[&str],
) -> EncodingCheckFailure {
    EncodingCheckFailure::Read(sentence(language, label, arguments))
}

/// 書き出しの段の文 `label` を `arguments` で埋めた文。
pub(crate) fn sentence(language: Language, label: PaletteSplitWord, arguments: &[&str]) -> String {
    wording::fill(
        language,
        Word::Palette(PaletteWord::Split(label)),
        arguments,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_incomplete_run_lists_the_created_and_the_missing_names_without_folders() {
        let folder = Path::new("folder");
        let [review, ok, run] =
            ["a.review.csv", "a.ok.csv", "a.run.csv"].map(|name| folder.join(name));
        let failure = PairFailure::Incomplete {
            created: vec![review],
            missing: vec![ok, run],
        };
        assert_eq!(
            pair_failure(failure, Language::Japanese),
            EncodingCheckFailure::Read(String::from(
                "未完了: a.review.csv はできましたが、a.ok.csv、a.run.csv はできていません"
            ))
        );
        let later = PairFailure::Incomplete {
            created: vec![folder.join("a.review.csv"), folder.join("a.ok.csv")],
            missing: vec![folder.join("a.run.csv")],
        };
        assert_eq!(
            pair_failure(later, Language::English),
            EncodingCheckFailure::Read(String::from(
                "Incomplete: a.review.csv, a.ok.csv was created, but a.run.csv was not"
            ))
        );
    }
}
