//! 文言の表: 日本語の知らせ（操作の結果・状態の行の右側）（ADR 0011 の決定 2）。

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
use crate::notice_word::NoticeWord;

/// 語 `word` の日本語の型紙。
pub(crate) const fn text(word: NoticeWord) -> &'static str {
    match word {
        NoticeWord::SettingsUnsaved => "設定を保存できませんでした（この起動の間だけ有効です）",
        NoticeWord::Find(word) => find(word),
        NoticeWord::Replace(word) => replace(word),
        NoticeWord::Paste(word) => paste(word),
        NoticeWord::Copy(word) => copy(word),
        NoticeWord::View(word) => view(word),
        NoticeWord::Edit(word) => edit(word),
        NoticeWord::Save(word) => save(word),
        NoticeWord::SaveProblem(word) => save_problem(word),
        NoticeWord::Reading(word) => reading(word),
        NoticeWord::Rows(word) => rows(word),
        NoticeWord::Columns(word) => columns(word),
        NoticeWord::Outside(word) => outside(word),
        NoticeWord::Export(word) => export(word),
        NoticeWord::Totals(word) => totals(word),
        NoticeWord::Sheet(word) => sheet(word),
    }
}

/// 探した結果の知らせ。
const fn find(word: NoticeFindWord) -> &'static str {
    match word {
        NoticeFindWord::HeaderProblemAt => "見出しの {0} 行目に問題があります（F8 で次へ）",
        NoticeFindWord::Wrapped => "表の端まで探して、反対の端から続けて見つけました",
        NoticeFindWord::NotFound => "見つかりませんでした",
        NoticeFindWord::Stopped => "探すのをやめました",
        NoticeFindWord::Failed => "ファイルを読めなかったので、探すのをやめました",
        NoticeFindWord::NothingToRepeat => "続けて探すものがありません（Ctrl+F で探す）",
        NoticeFindWord::BrokenPattern => {
            "正規表現の式を読めないので探しませんでした（Alt+R で文字どおりに）"
        }
        NoticeFindWord::EditedStructure => "変えた所があります。保存した後に検査し直します",
        NoticeFindWord::NoRagged => "列の数が違う行は見つかりませんでした",
        NoticeFindWord::NoShape => "見出しの列の数が決まらないので、列の数を比べられません",
        NoticeFindWord::NoUnclosedQuote => {
            "閉じていない引用符は見つかっていません（索引を作り終えると分かります）"
        }
    }
}

/// 置き換えた結果の知らせ。
const fn replace(word: NoticeReplaceWord) -> &'static str {
    match word {
        NoticeReplaceWord::Replaced => "{0} セルを置き換えました{1}（Ctrl+Z で戻す）",
        NoticeReplaceWord::NothingToReplace => "置き換えるセルがありませんでした{0}",
        NoticeReplaceWord::TooMany => {
            "100 万セルを超えるので置き換えませんでした（範囲や条件を狭めてください）"
        }
        NoticeReplaceWord::Changed => {
            "数えている間に表が変わったので置き換えませんでした（もう一度数えてください）"
        }
        NoticeReplaceWord::Stopped => "置き換えるのをやめました",
        NoticeReplaceWord::Failed => "ファイルを読めなかったので、置き換えるのをやめました",
        NoticeReplaceWord::SkippedNote => {
            "・1 MiB で切り詰めた {0} 行は値の全体が見えないので飛ばしました"
        }
    }
}

/// 貼り付けと切り取りの知らせ。
const fn paste(word: NoticePasteWord) -> &'static str {
    match word {
        NoticePasteWord::Cut => {
            "{0} 行 × {1} 列を切り取りました（貼るまで元は残ります・Esc でやめる）"
        }
        NoticePasteWord::Unread => "貼る所の行をファイルから読めなかったので貼りませんでした",
        NoticePasteWord::CutManyRanges => {
            "離れた範囲は切り取れません（1 つの範囲を選んでください）"
        }
        NoticePasteWord::TooLarge => {
            "貼り付けが大きすぎるので貼りませんでした（100 万セル・64 MiB まで）"
        }
        NoticePasteWord::AwaitIndex => {
            "表の終わりを越えるかもしれないので、行を数え終えてから貼ってください（今は見えている所までしか数えていません）"
        }
        NoticePasteWord::Pasted => "{0} 行 × {1} 列を貼りました",
        NoticePasteWord::Moved => "{0} 行 × {1} 列を移しました",
        NoticePasteWord::AddedColumns => "{0}（{1} 列を足しました）",
        NoticePasteWord::AddedRows => "{0}（{1} 行を足しました）",
        NoticePasteWord::AddedBoth => "{0}（{1} 行と {2} 列を足しました）",
    }
}

/// コピーの知らせ。
const fn copy(word: NoticeCopyWord) -> &'static str {
    match word {
        NoticeCopyWord::Copied => "{0} 行 × {1} 列をコピーしました",
        NoticeCopyWord::CopiedCut => {
            "{0} 行 × {1} 列をコピーしました（うち {2} 行は 1 MiB で切り詰めた値）"
        }
        NoticeCopyWord::TooLarge => "選択が大きすぎるのでコピーしませんでした",
        NoticeCopyWord::LooksBinary => "文字のファイルではないようです（NUL のバイトがあります）",
        NoticeCopyWord::RangesNotAligned => {
            "離れた範囲は、行か列がそろっていないとコピーできません"
        }
        NoticeCopyWord::AwaitsIndex => {
            "ファイルの終わりまでの行を数え終えてからコピーしてください（索引を作っています）"
        }
        NoticeCopyWord::Failed => "クリップボードへコピーできませんでした",
        NoticeCopyWord::Nothing => "コピーする行がありません",
    }
}

/// 表示と窓の知らせ。
const fn view(word: NoticeViewWord) -> &'static str {
    match word {
        NoticeViewWord::Zoom => "文字の大きさ {0}%",
        NoticeViewWord::FocusMotionOn => "カーソルの枠の動き: オン",
        NoticeViewWord::FocusMotionOff => "カーソルの枠の動き: オフ",
        NoticeViewWord::Theme => "配色 {0}（{1} / {2}）",
        NoticeViewWord::FrozenOff => "列の固定を外しました",
        NoticeViewWord::Frozen => "左の {0} 列を固定しました（横に動いても残ります）",
        NoticeViewWord::NewWindowFailed => "新しい表の窓を開けませんでした",
        NoticeViewWord::DropInPane => "ファイルをこの窓にドロップすると隣のペインで開きます",
        NoticeViewWord::NoFileChooser => {
            "ここではファイルを選ぶ画面を出せません。開くファイルは窓に落とすか、起動のときに渡してください"
        }
    }
}

/// 編集と読み取り専用の知らせ。
const fn edit(word: NoticeEditWord) -> &'static str {
    match word {
        NoticeEditWord::Undone => "元に戻しました（{0} セル）",
        NoticeEditWord::Redone => "やり直しました（{0} セル）",
        NoticeEditWord::NothingToUndo => "元に戻すものがありません",
        NoticeEditWord::NothingToRedo => "やり直すものがありません",
        NoticeEditWord::CutRecord => {
            "1 MiB で切り詰めた行のセルは直せません（行の全体を読めないので、正しく保存できません）"
        }
        NoticeEditWord::MissingCell => "この行には、この列のセルがありません",
        NoticeEditWord::NoHeaderToRename => {
            "見出しの行が無いので、列の名前を直せません（パレットの「見出しの行を選ぶ…」で決められます）"
        }
        NoticeEditWord::TrimNoShape => "見出しの列の数が決まらないので、余計なセルを比べられません",
        NoticeEditWord::TrimNone => "この行に、見出しの列より右へはみ出したセルはありません",
        NoticeEditWord::Trimmed => {
            "見出しの列より右のセル {0} 個を消しました（Ctrl+Z で戻す · 保存で行が短くなります）"
        }
        NoticeEditWord::ReadOnlyOn => "読み取り専用にしました（表を変える操作はしません）",
        NoticeEditWord::ReadOnlyOff => "読み取り専用を外しました",
        NoticeEditWord::ReadOnlyRefused => {
            "読み取り専用です。直すには Ctrl+Shift+P の「読み取り専用を切り替える」で外してください"
        }
        NoticeEditWord::OpenedLocked => {
            "ほかのアプリ（Excel など）が開いているので、読み取り専用で開きました"
        }
        NoticeEditWord::OpenedDenied => "書き込みの権限が無いので、読み取り専用で開きました",
    }
}

/// 保存の知らせ。
const fn save(word: NoticeSaveWord) -> &'static str {
    match word {
        NoticeSaveWord::NothingToSave => "変えた所が無いので保存しませんでした",
        NoticeSaveWord::StillSaving => "保存しています。終わるまで直せません",
        NoticeSaveWord::ReopenFailed => {
            "保存しました。開き直せなかったので、表示は保存の前のままです"
        }
        NoticeSaveWord::Saved => "保存しました（{0} セル · {1} のまま）",
        NoticeSaveWord::SavedArranged => "保存しました（{0} セル · 行と列の並びも · {1} のまま）",
        NoticeSaveWord::SavedPlain => "保存しました",
        NoticeSaveWord::Unrepresentable => {
            "{0} の「{1}」U+{2} は {3} で表せないので保存できませんでした（字を替えてから Ctrl+S · 直した値は残っています）"
        }
        NoticeSaveWord::UnrepresentableMany => {
            "{0} の「{1}」U+{2} は {3} で表せないので保存できませんでした（この字のセル {4} · 字を替えてから Ctrl+S · 直した値は残っています）"
        }
    }
}

/// 保存できなかった理由の知らせ。
const fn save_problem(word: NoticeSaveProblemWord) -> &'static str {
    match word {
        NoticeSaveProblemWord::ChangedOutside => {
            "開いた後にほかのアプリがファイルを変えたので、上書きしませんでした"
        }
        NoticeSaveProblemWord::Locked => {
            "ほかのアプリがファイルを開いているので保存できませんでした"
        }
        NoticeSaveProblemWord::Unrepresentable => {
            "「{0}」はファイルの文字コードで表せないので保存できませんでした"
        }
        NoticeSaveProblemWord::HardLinked => "ハードリンクのあるファイルなので保存しませんでした",
        NoticeSaveProblemWord::NoSpace => {
            "保存先の空きが足りないので保存しませんでした（必要 {0}・空き {1}）"
        }
        NoticeSaveProblemWord::Interrupted => {
            "保存の途中で、ファイルの入れ替えが止まりました。新しい内容は同じフォルダの .nene-ledger-*.tmp に残っています"
        }
        NoticeSaveProblemWord::Unplannable => "書き換えた行を読めないので保存できませんでした",
        NoticeSaveProblemWord::Cancelled => "保存をやめました。ファイルは元のままです",
        NoticeSaveProblemWord::Untitled => {
            "新しい表にはまだファイルがありません。Ctrl+Shift+S で名前を付けて保存してください"
        }
        NoticeSaveProblemWord::Other => "保存できませんでした",
        NoticeSaveProblemWord::Kept => "{0}（直した値は残っています）",
        NoticeSaveProblemWord::KeptLocked => {
            "{0}（直した値は残っています · そのアプリを閉じてから Ctrl+S · 名前を付けて保存は Ctrl+Shift+S）"
        }
        NoticeSaveProblemWord::Bytes => "{0} バイト",
    }
}

/// 読み方と判別の知らせ。
const fn reading(word: NoticeReadingWord) -> &'static str {
    match word {
        NoticeReadingWord::NeedsFile => {
            "新しい表は読み方を変えられません（名前を付けて保存してからにしてください）"
        }
        NoticeReadingWord::NeedsSave => {
            "変えた所がある間は読み方を変えられません（先に Ctrl+S で保存してください）"
        }
        NoticeReadingWord::MemoryChanged => {
            "ファイルが変わっていたので、覚えていた読み方を使わず、自動で判別しました"
        }
        NoticeReadingWord::MemoryUnavailable => {
            "覚えていた読み方を読めなかったので、自動で判別しました（設定は変えていません）"
        }
        NoticeReadingWord::MemoryUnsaved => {
            "読み方を覚えられませんでした（表の操作は済んでいます）"
        }
        NoticeReadingWord::BothUnsure => {
            "文字コードと区切りの判別が確かではありません（{0} で開きました）· 選び直すのは Ctrl+Shift+P →「文字コード」/「判別」"
        }
        NoticeReadingWord::EncodingUnsure => {
            "文字コードの判別が確かではありません（{0} で開きました）· 選び直すのは Ctrl+Shift+P →「文字コード」"
        }
        NoticeReadingWord::QuotingUnsure => {
            "{0}は確かです。引用符の扱いが決まりません（{1} で開きました・{2} もありえます）· 選び直すのは Ctrl+Shift+P →「判別」"
        }
        NoticeReadingWord::DialectUnsureRival => {
            "区切りと引用符の判別が確かではありません（{0} で開きました・{1} もありえます）· 選び直すのは Ctrl+Shift+P →「判別」"
        }
        NoticeReadingWord::DialectUnsure => {
            "区切りと引用符の判別が確かではありません（{0} で開きました）· 選び直すのは Ctrl+Shift+P →「判別」"
        }
        NoticeReadingWord::DialectName => "{0}・{1}",
    }
}

/// 行の足し消しの知らせ。
const fn rows(word: NoticeRowsWord) -> &'static str {
    match word {
        NoticeRowsWord::Inserted => "{0} 行を足しました",
        NoticeRowsWord::Duplicated => "{0} 行を複製しました（Ctrl+Z で戻す）",
        NoticeRowsWord::Moved => "{0} 行を移しました（Ctrl+Z で戻す）",
        NoticeRowsWord::Removed => "{0} 行を消しました（Ctrl+Z で戻す）",
        NoticeRowsWord::Undone => "元に戻しました（{0} 行）",
        NoticeRowsWord::Redone => "やり直しました（{0} 行）",
        NoticeRowsWord::Unread => "行を読めなかったので、操作をやめました",
        NoticeRowsWord::TooMany => "行が多すぎるので、この操作はできません（{0} 行まで）",
        NoticeRowsWord::AwaitIndex => {
            "表の末尾は、行の数が分かってから扱えます（索引を作っています）"
        }
    }
}

/// 列の足し消しの知らせ。
const fn columns(word: NoticeColumnsWord) -> &'static str {
    match word {
        NoticeColumnsWord::FormulaRewritten => "式の列を書き直しました（{0} 行 · Ctrl+Z で戻す）",
        NoticeColumnsWord::FormulaReason => "{0} {1}",
        NoticeColumnsWord::FormulaNameTaken => {
            "その名前の列は既にあります（別の名前にしてください）"
        }
        NoticeColumnsWord::FormulaText => "式: {0}",
        NoticeColumnsWord::FormulaWritten => "式の列を右に足しました（{0} 行 · Ctrl+Z で戻す）",
        NoticeColumnsWord::FormulaBlank => "結果が空 {0} 行（{1}）",
        NoticeColumnsWord::FormulaPercent => "% を数に読み替えた {0} 行",
        NoticeColumnsWord::UnreadableFormula => "式を読めません（欄の下の案内を見てください）",
        NoticeColumnsWord::Inserted => "{0} 列を足しました",
        NoticeColumnsWord::Removed => "{0} 列を消しました（Ctrl+Z で戻す）",
        NoticeColumnsWord::Undone => "元に戻しました（{0} 列）",
        NoticeColumnsWord::Redone => "やり直しました（{0} 列）",
        NoticeColumnsWord::Reordered => {
            "入れ替えた列が離れているので足し消しできません（先に「列の並びを元に戻す」）"
        }
        NoticeColumnsWord::KeepOne => "列を全部は消せません（1 列は残してください）",
        NoticeColumnsWord::Moved => "{0} 列を移しました（Ctrl+Z で戻す）",
        NoticeColumnsWord::Duplicated => "{0} 列を複製しました（Ctrl+Z で戻す）",
        NoticeColumnsWord::FormulaAwaitIndex => "索引の作成後に計算列を使えます",
        NoticeColumnsWord::FormulaView => {
            "計算列を使うには並べ替え・絞り込みを解除し、全行を再表示してください"
        }
        NoticeColumnsWord::FormulaLimit => {
            "計算列は {1} 行まで（見出しと前書きを含めて現在 {0} 行）"
        }
        NoticeColumnsWord::AwaitIndex => {
            "列の複製・分割・結合は、行の数が分かってからできます（索引を作っています）"
        }
        NoticeColumnsWord::Split => {
            "列を分けて、右に {0} 列を足しました（元の列は残っています · Ctrl+Z で戻す）"
        }
        NoticeColumnsWord::Joined => {
            "{0} 列をつないで、右に 1 列を足しました（元の列は残っています · Ctrl+Z で戻す）"
        }
        NoticeColumnsWord::SplitNeedsOne => "分けるのは 1 列だけです（列を 1 つ選んでください）",
        NoticeColumnsWord::JoinNeedsTwo => {
            "つなぐ列を、続けて 2 列以上選んでください（列の見出しを押してから Shift を押しながら隣を押す）"
        }
        NoticeColumnsWord::UnreadableSplit => {
            "分け方を読めません（文字どおりなら区切りの字 · 正規表現なら分ける所に当たる式 · 固定幅なら 3,5 のように打ってください）"
        }
        NoticeColumnsWord::NothingSplits => {
            "その分け方では、どの行の値も分かれません（列は足していません）"
        }
    }
}

/// 外からの変更と読み直しの知らせ。
const fn outside(word: NoticeOutsideWord) -> &'static str {
    match word {
        NoticeOutsideWord::Changed => "ファイルが外で変わりました · F5 で読み直す",
        NoticeOutsideWord::ChangedEdited => {
            "ファイルが外で変わりました · 直した値は残っています · 捨てて読み直すなら F5"
        }
        NoticeOutsideWord::Missing => {
            "ファイルが見つかりません（消されたか動かされました）· 戻したら F5 で読み直す"
        }
        NoticeOutsideWord::MissingEdited => {
            "ファイルが見つかりません（消されたか動かされました）· 直した値は残っています"
        }
        NoticeOutsideWord::DiscardToReload => {
            "直した値を捨てて読み直すなら、もう一度 F5（ほかのキーでやめる）"
        }
        NoticeOutsideWord::Reloaded => "読み直しました（読み方は同じ）",
        NoticeOutsideWord::ReloadFailed => {
            "読み直せませんでした（ファイルを開けません）。表は前のままです"
        }
        NoticeOutsideWord::NothingToReload => "新しい表には、読み直すファイルがありません",
    }
}

/// 書き出しの知らせ。
const fn export(word: NoticeExportWord) -> &'static str {
    match word {
        NoticeExportWord::Written => "書き出しました（{0}）· 今のファイルはそのままです",
        NoticeExportWord::Busy => "書き出しています。終わるまで直せません",
        NoticeExportWord::Unrepresentable => {
            "{0} で表せない字のセルが {1} 個あるので、書き出しませんでした（最初のセルへ移りました）"
        }
        NoticeExportWord::SameFile => {
            "書き出す先が今のファイルと同じです。別の名前を選んでください（書き出していません）"
        }
        NoticeExportWord::Cancelled => "書き出しをやめました。書き出す先は作っていません",
        NoticeExportWord::NoSpace => {
            "書き出す先の空きが足りないので、書き出しませんでした（必要 {0}・空き {1}）"
        }
        NoticeExportWord::Locked => {
            "書き出す先をほかのアプリが開いているので、書き出せませんでした（そのアプリを閉じてから、もう一度書き出してください）"
        }
        NoticeExportWord::ChangedOutside => {
            "書き出しの間にファイルが外で変わったので、書き出しをやめました"
        }
        NoticeExportWord::Unplannable => "読めない行か長すぎる行があるので、書き出せませんでした",
        NoticeExportWord::Failed => "書き出せませんでした",
    }
}

/// 選んだ範囲の集計の文。
const fn totals(word: NoticeTotalsWord) -> &'static str {
    match word {
        NoticeTotalsWord::Estimate => "概算",
        NoticeTotalsWord::DetailLimit => "集計上限を超えました",
        NoticeTotalsWord::Selection => "選択範囲",
        NoticeTotalsWord::ChooseCells => "範囲または列を選んでください",
        NoticeTotalsWord::Counting => "合計を計算しています {0}%（Esc でやめる）",
        NoticeTotalsWord::Stopped => "合計の計算をやめました",
        NoticeTotalsWord::Failed => "合計を出せませんでした",
        NoticeTotalsWord::Truncated => "長い行の全体を読めないので、合計を出せません",
        NoticeTotalsWord::RaggedHead => "列の数が違う行",
        NoticeTotalsWord::RaggedRows => "列の数が違う行 {0} を含む",
        NoticeTotalsWord::Count => "件数 {0}",
        NoticeTotalsWord::AllRows => "{0}（全行）",
        NoticeTotalsWord::VisibleRows => "{0}（表示行）",
        NoticeTotalsWord::Numbers => "数値 {0}",
        NoticeTotalsWord::NoNumbers => "数値なし",
        NoticeTotalsWord::MixedCurrencies => "⚠ 円とドルが混ざっています",
        NoticeTotalsWord::Sum => "合計 {0}",
        NoticeTotalsWord::Overflow => "桁あふれ",
        NoticeTotalsWord::Median => "中央値 {0}",
        NoticeTotalsWord::Quartile => "第{0}四分位点 {1}",
        NoticeTotalsWord::Histogram => "ヒストグラム",
        NoticeTotalsWord::QuartileLimit => "正確な四分位点・分布は数値 {0} 件まで",
        NoticeTotalsWord::Average => "平均 {0}",
        NoticeTotalsWord::Range => "範囲 {0}〜{1}",
        NoticeTotalsWord::Rewritten => "表記を読み替えた {0}",
        NoticeTotalsWord::NotNumbers => "数でない {0}",
        NoticeTotalsWord::Empties => "空 {0}",
    }
}

/// 式のファイルの知らせ。
const fn sheet(word: NoticeSheetWord) -> &'static str {
    match word {
        NoticeSheetWord::NoFormulas => "式で作った列がありません",
        NoticeSheetWord::Empty => "式のファイルに式がありません",
        NoticeSheetWord::Form => {
            "式のファイルの {0} 行目を読めません（「名前 = 式」の形にしてください）"
        }
        NoticeSheetWord::Name => "式のファイルの {0} 行目: その名前の列は既にあります",
        NoticeSheetWord::Formula => "式のファイルの {0} 行目の式を読めません: {1}",
        NoticeSheetWord::Cycle => "式のファイルの {0} 行目で参照が循環しています",
        NoticeSheetWord::Read => "式のファイルから {0} 列を足しました（Ctrl+Z で戻す）",
        NoticeSheetWord::Written => "式を {0} 本書き出しました",
        NoticeSheetWord::Unwritable => "式のファイルに書けませんでした",
        NoticeSheetWord::TooLarge => "式のファイルが大きすぎるため書き出せませんでした",
        NoticeSheetWord::Unreadable => {
            "式のファイルを読めませんでした（UTF-8 のテキスト・1 MB まで）"
        }
        NoticeSheetWord::Source => "開いている表のファイルには式を書き出せません",
    }
}
