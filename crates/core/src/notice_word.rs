//! 知らせ（操作の結果・状態の行の右側）の語（FR-034・ADR 0011 の決定 2）。まとまりごとの `enum` に分けて持つ
//! （1 つの `match` が関数の行数の上限に収まらないので。操作の名前の語と同じ形）。

use alloc::vec::Vec;

use crate::notice_columns_word::NoticeColumnsWord;
use crate::notice_copy_word::NoticeCopyWord;
use crate::notice_edit_word::NoticeEditWord;
use crate::notice_export_word::NoticeExportWord;
use crate::notice_find_word::NoticeFindWord;
use crate::notice_outside_word::NoticeOutsideWord;
use crate::notice_paste_word::NoticePasteWord;
use crate::notice_reading_word::NoticeReadingWord;
use crate::notice_replace_word::NoticeReplaceWord;
use crate::notice_rows_word::NoticeRowsWord;
use crate::notice_save_problem_word::NoticeSaveProblemWord;
use crate::notice_save_word::NoticeSaveWord;
use crate::notice_sheet_word::NoticeSheetWord;
use crate::notice_totals_word::NoticeTotalsWord;
use crate::notice_view_word::NoticeViewWord;

/// 知らせ（操作の結果・状態の行の右側）の語。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeWord {
    /// 設定を保存できなかった。
    SettingsUnsaved,
    /// 探した結果の知らせ。
    Find(NoticeFindWord),
    /// 置き換えた結果の知らせ。
    Replace(NoticeReplaceWord),
    /// 貼り付けと切り取りの知らせ。
    Paste(NoticePasteWord),
    /// コピーの知らせ。
    Copy(NoticeCopyWord),
    /// 表示と窓の知らせ。
    View(NoticeViewWord),
    /// 編集と読み取り専用の知らせ。
    Edit(NoticeEditWord),
    /// 保存の知らせ。
    Save(NoticeSaveWord),
    /// 保存できなかった理由の知らせ。
    SaveProblem(NoticeSaveProblemWord),
    /// 読み方と判別の知らせ。
    Reading(NoticeReadingWord),
    /// 行の足し消しの知らせ。
    Rows(NoticeRowsWord),
    /// 列の足し消しの知らせ。
    Columns(NoticeColumnsWord),
    /// 外からの変更と読み直しの知らせ。
    Outside(NoticeOutsideWord),
    /// 書き出しの知らせ。
    Export(NoticeExportWord),
    /// 選んだ範囲の集計の文。
    Totals(NoticeTotalsWord),
    /// 式のファイルの知らせ。
    Sheet(NoticeSheetWord),
}

impl NoticeWord {
    /// 全部の語（文言の表の試験が、全部の言語で確かめる）。
    #[must_use]
    pub fn all() -> Vec<Self> {
        let mut all = Vec::from([Self::SettingsUnsaved]);
        all.extend(NoticeFindWord::ALL.map(Self::Find));
        all.extend(NoticeReplaceWord::ALL.map(Self::Replace));
        all.extend(NoticePasteWord::ALL.map(Self::Paste));
        all.extend(NoticeCopyWord::ALL.map(Self::Copy));
        all.extend(NoticeViewWord::ALL.map(Self::View));
        all.extend(NoticeEditWord::ALL.map(Self::Edit));
        all.extend(NoticeSaveWord::ALL.map(Self::Save));
        all.extend(NoticeSaveProblemWord::ALL.map(Self::SaveProblem));
        all.extend(NoticeReadingWord::ALL.map(Self::Reading));
        all.extend(NoticeRowsWord::ALL.map(Self::Rows));
        all.extend(NoticeColumnsWord::ALL.map(Self::Columns));
        all.extend(NoticeOutsideWord::ALL.map(Self::Outside));
        all.extend(NoticeExportWord::ALL.map(Self::Export));
        all.extend(NoticeTotalsWord::ALL.map(Self::Totals));
        all.extend(NoticeSheetWord::ALL.map(Self::Sheet));
        all
    }
}
