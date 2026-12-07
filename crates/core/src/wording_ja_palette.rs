//! 文言の表: 日本語のパレット（見出し・欄の案内・段の文）（ADR 0011 の決定 2）。

use crate::palette_about_word::PaletteAboutWord;
use crate::palette_aspect_word::PaletteAspectWord;
use crate::palette_columns_word::PaletteColumnsWord;
use crate::palette_encoding_word::PaletteEncodingWord;
use crate::palette_export_word::PaletteExportWord;
use crate::palette_field_word::PaletteFieldWord;
use crate::palette_find_word::PaletteFindWord;
use crate::palette_heading_word::PaletteHeadingWord;
use crate::palette_hint_word::PaletteHintWord;
use crate::palette_key_word::PaletteKeyWord;
use crate::palette_reading_word::PaletteReadingWord;
use crate::palette_repair_word::PaletteRepairWord;
use crate::palette_row_word::PaletteRowWord;
use crate::palette_structure_word::PaletteStructureWord;
use crate::palette_word::PaletteWord;

/// 語 `word` の日本語の型紙。
pub(crate) const fn text(word: PaletteWord) -> &'static str {
    match word {
        PaletteWord::Theme => "配色",
        PaletteWord::Heading(word) => heading(word),
        PaletteWord::Field(word) => field(word),
        PaletteWord::Columns(word) => columns(word),
        PaletteWord::Find(word) => find(word),
        PaletteWord::Hint(word) => hint(word),
        PaletteWord::Row(word) => row(word),
        PaletteWord::Reading(word) => reading(word),
        PaletteWord::Aspect(word) => aspect(word),
        PaletteWord::Export(word) => export(word),
        PaletteWord::Key(word) => key(word),
        PaletteWord::About(word) => about(word),
        PaletteWord::Encoding(word) => encoding(word),
        PaletteWord::Repair(word) => repair(word),
        PaletteWord::Structure(word) => structure(word),
    }
}

/// 何も打っていない操作の一覧の見出し。
const fn heading(word: PaletteHeadingWord) -> &'static str {
    match word {
        PaletteHeadingWord::Recent => "最近使った操作",
        PaletteHeadingWord::Frequent => "よく使う",
        PaletteHeadingWord::File => "ファイル",
        PaletteHeadingWord::Find => "探す・置き換える",
        PaletteHeadingWord::Edit => "編集",
        PaletteHeadingWord::RowsColumns => "行と列",
        PaletteHeadingWord::MoveSelect => "移動と選択",
        PaletteHeadingWord::Reading => "読み方・文字コード（文字化けしたとき）",
        PaletteHeadingWord::View => "表示",
        PaletteHeadingWord::Help => "ヘルプ",
    }
}

/// 欄が空のときの案内。
const fn field(word: PaletteFieldWord) -> &'static str {
    match word {
        PaletteFieldWord::Commands => "したいことを打って探す（例: 保存・置換・文字化け）",
        PaletteFieldWord::GoTo => "行の番号（例: 1200、列も選ぶなら 1200,3）",
        PaletteFieldWord::Find => "探す文字（Enter で次・Shift+Enter で前）",
        PaletteFieldWord::SavePath => "保存先のファイルの道筋（例: /srv/data/表.csv）",
        PaletteFieldWord::ExportPath => {
            "書き出す先のファイルの道筋（例: /srv/data/表-書き出し.csv）"
        }
        PaletteFieldWord::RoundtripSave => "保存を続けますか（↑ ↓ で選ぶ・Enter 確定）",
        PaletteFieldWord::RoundtripExport => "書き出しを続けますか（↑ ↓ で選ぶ・Enter 確定）",
        PaletteFieldWord::Export => "書き出す形式を選ぶ（↑ ↓ で行 · ← → で値）",
        PaletteFieldWord::Keys => "キーか操作の名前で絞る（例: ctrl, shift, kopi-）",
        PaletteFieldWord::About => "このアプリについて（Esc で閉じる）",
        PaletteFieldWord::Problems => "問題の一覧（Enter で最初の行へ）",
        PaletteFieldWord::EncodingIssues => "文字コードの問題（Enter で移動・Esc で中止）",
        PaletteFieldWord::Themes => "配色の名前を英字で（例: solarized）",
        PaletteFieldWord::Candidates => "英字で絞る（例: tab, comma）。上から判別の点数の順",
    }
}

/// 列の分割と結合の段の文。
const fn columns(word: PaletteColumnsWord) -> &'static str {
    match word {
        PaletteColumnsWord::SplitLiteral => "分ける区切りの字（例: - や空白）",
        PaletteColumnsWord::SplitPattern => "分ける所の正規表現（例: [-/年月]）",
        PaletteColumnsWord::SplitWidths => "字の数をカンマで並べる（例: 3,5,2）",
        PaletteColumnsWord::Join => "つなぐ区切りの字（空のままでもよい）",
        PaletteColumnsWord::SplitHint => "Enter で右に列を足す（元の列は残る）· Tab で分け方：{0}",
        PaletteColumnsWord::JoinHint => {
            "Enter で、選んだ列をつないだ 1 列を右に足す（元の列は残る）"
        }
        PaletteColumnsWord::SplitEmpty => "打つと、見えている行の分け方をここに見せます",
        PaletteColumnsWord::JoinEmpty => "区切りを打たなければ、そのままつなぎます",
    }
}

/// 探す段と置換の段の文。
const fn find(word: PaletteFindWord) -> &'static str {
    match word {
        PaletteFindWord::MatchCase => "大小を区別",
        PaletteFindWord::WholeCell => "セル全体",
        PaletteFindWord::Regex => "正規表現",
        PaletteFindWord::MatchWidth => "全角半角を区別",
        PaletteFindWord::MatchKana => "ひら/カタを区別",
        PaletteFindWord::FindLabel => "探す",
        PaletteFindWord::ReplaceLabel => "置換後",
        PaletteFindWord::FindText => "探す文字",
        PaletteFindWord::ReplaceText => "置き換える文字（空なら当たった所を消す）",
        PaletteFindWord::BrokenRegex => "読めない正規表現",
        PaletteFindWord::ReplaceScoped => "{0} · Enter 置き換えて次へ · Alt+A 全部",
        PaletteFindWord::ReplaceKeys => "Enter 置き換えて次へ · Alt+A 全部 · Tab 欄を替える",
    }
}

/// 欄の下の案内と、候補の所に出す 1 行。
const fn hint(word: PaletteHintWord) -> &'static str {
    match word {
        PaletteHintWord::TryTheme => "Enter で決める · Esc で戻す · 試し中: {0}",
        PaletteHintWord::TryReopen => "Enter で開き直す · Esc で戻す · 試し中: {0}",
        PaletteHintWord::ExportTurn => "Enter か ← → で値を替える · 今のファイルは変えません",
        PaletteHintWord::ExportChoose => "Enter で書き出す先を選ぶ · 今のファイルは変えません",
        PaletteHintWord::RoundtripCells => {
            "読み戻すと字が変わる可能性：{0} セル（円記号・上線など）"
        }
        PaletteHintWord::GoToHelp => "数字で行の番号を（列も選ぶなら 1200,3）",
        PaletteHintWord::GoToRow => "Enter で {0} 行目 へ",
        PaletteHintWord::GoToCell => "Enter で {0} 行目 · {1} 列目 へ",
        PaletteHintWord::Overwrite => {
            "このファイルは既にあります。Enter をもう一度で上書き・Esc でやめる"
        }
        PaletteHintWord::SaveHere => {
            "Enter で、この道筋に名前を付けて保存する（方言と文字コードは今のまま）"
        }
        PaletteHintWord::ExportHere => "Enter で書き出す（{0}）",
        PaletteHintWord::NoMatch => "“{0}” に合う{1}は無い",
        PaletteHintWord::Planned => "「{0}」はまだありません（今後の版で足す予定です）",
    }
}

/// 候補の行の名前・右の字・候補の呼び名。
const fn row(word: PaletteRowWord) -> &'static str {
    match word {
        PaletteRowWord::Command => "操作",
        PaletteRowWord::Key => "キー",
        PaletteRowWord::Line => "行",
        PaletteRowWord::Kind => "種類",
        PaletteRowWord::Problem => "問題",
        PaletteRowWord::Language => "言語",
        PaletteRowWord::Candidate => "候補",
        PaletteRowWord::Light => "ライト",
        PaletteRowWord::Dark => "ダーク",
        PaletteRowWord::CurrentTheme => "今の配色 · {0}",
        PaletteRowWord::Count => "{0} 件",
        PaletteRowWord::InspectEncoding => "取り消して問題の一覧を開く",
        PaletteRowWord::EnterToGo => "Enter で移動",
        PaletteRowWord::Score => "{0}% · {1} 列",
        PaletteRowWord::RoundtripSave => "字が変わる可能性を確認して保存する",
        PaletteRowWord::RoundtripSaveStop => "保存をやめる",
        PaletteRowWord::RoundtripExport => "字が変わる可能性を確認して書き出す",
        PaletteRowWord::RoundtripExportStop => "書き出しをやめる",
    }
}

/// 読み方の候補の名前。
const fn reading(word: PaletteReadingWord) -> &'static str {
    match word {
        PaletteReadingWord::UnclosedToEnd => "終わりまでを 1 つのセルにする（既定・RFC 4180）",
        PaletteReadingWord::UnclosedLiteral => {
            "閉じない引用符を文字として読む（その先はふつうに切る）"
        }
        PaletteReadingWord::NoHeader => "見出しなし",
        PaletteReadingWord::HeaderOne => "{0} 行目が見出し",
        PaletteReadingWord::HeaderRange => "{0}〜{1} 行目が見出し",
        PaletteReadingWord::QuoteRfc => "引用符の中の \"\" で引用符（RFC 4180）",
        PaletteReadingWord::QuoteSingle => "シングルクォート（'）で囲む",
        PaletteReadingWord::QuoteOther => "{0} で囲み、{0}{0} で {0} を書く",
        PaletteReadingWord::QuoteBackslash => "引用符の中の \\ で逃がす",
        PaletteReadingWord::QuoteOtherBackslash => "{0} で囲み、中は \\ で逃がす",
        PaletteReadingWord::NoQuoteBackslash => "引用符なし・\\ で逃がす",
        PaletteReadingWord::Plain => "引用もエスケープもしない",
        PaletteReadingWord::Dialect => "{0}・{1}",
        PaletteReadingWord::Current => "今の読み方",
    }
}

/// 読み方の面ごとの欄の案内・呼び名と、文字コードの注。
const fn aspect(word: PaletteAspectWord) -> &'static str {
    match word {
        PaletteAspectWord::FilterDelimiter => "英字で絞るか、区切りの字を 1 つ打つ（例: tab, #）",
        PaletteAspectWord::FilterEncoding => "英字で絞る（例: sjis, utf8）",
        PaletteAspectWord::FilterQuoting => "英字で絞る（例: single）",
        PaletteAspectWord::FilterHeader => "行の番号で絞る（例: 2・2-3）",
        PaletteAspectWord::FilterUnclosed => "英字で絞る（例: literal）",
        PaletteAspectWord::Encoding => "文字コード",
        PaletteAspectWord::Delimiter => "区切り",
        PaletteAspectWord::Quoting => "引用符の扱い",
        PaletteAspectWord::HeaderRow => "見出しの行",
        PaletteAspectWord::UnclosedQuote => "閉じない引用符の読み方",
        PaletteAspectWord::NoteUtf8 => "多くの道具の標準",
        PaletteAspectWord::NoteUtf8Bom => "Excel で開ける UTF-8",
        PaletteAspectWord::NoteShiftJis => "Windows・Excel の日本語",
        PaletteAspectWord::NoteEucJp => "古い Unix の日本語",
        PaletteAspectWord::NoteWindows1252 => "欧文の Windows",
        PaletteAspectWord::NoteUtf16 => "Excel の Unicode テキスト",
    }
}

/// 書き出しの段の文。
const fn export(word: PaletteExportWord) -> &'static str {
    match word {
        PaletteExportWord::Tab => "タブ",
        PaletteExportWord::Semicolon => "セミコロン",
        PaletteExportWord::Pipe => "縦棒",
        PaletteExportWord::Comma => "カンマ",
        PaletteExportWord::AsNeeded => "要るときだけ",
        PaletteExportWord::AllCells => "すべてのセル",
        PaletteExportWord::Describe => "{0} · {1} · {2} · 引用符 {3}",
        PaletteExportWord::Encoding => "文字コード",
        PaletteExportWord::Delimiter => "区切り",
        PaletteExportWord::LineBreak => "改行",
        PaletteExportWord::Quotes => "引用符",
        PaletteExportWord::Write => "この形式で書き出す…",
    }
}

/// キーの一覧に出す、パレットに無い操作の名前。
const fn key(word: PaletteKeyWord) -> &'static str {
    match word {
        PaletteKeyWord::MoveCursor => "カーソルを動かす",
        PaletteKeyWord::ExtendSelection => "選択を広げる",
        PaletteKeyWord::Page => "1 画面ぶん動かす",
        PaletteKeyWord::RowEnds => "行の端へ移る",
        PaletteKeyWord::ExtendClick => "押したセルまで選択を広げる",
        PaletteKeyWord::AddRange => "離れた範囲を足す",
        PaletteKeyWord::Sideways => "横に動かす",
        PaletteKeyWord::WheelZoom => "文字の大きさを変える",
        PaletteKeyWord::NextTheme => "次の配色を試す",
        PaletteKeyWord::PreviousTheme => "前の配色を試す",
        PaletteKeyWord::Palette => "コマンドパレットを開く",
        PaletteKeyWord::Cancel => "やめる・元に戻す",
        PaletteKeyWord::EditCell => "セルを続きから直す（入力と編集を替える）",
        PaletteKeyWord::SwitchTyping => "字を打つ先をセルと詳細ペインで替える",
        PaletteKeyWord::ClearCell => "セルを空にする",
        PaletteKeyWord::BreakLine => "セルの中で改行する",
        PaletteKeyWord::FillSelection => "選んだ範囲のすべてのセルに書く",
        PaletteKeyWord::Advance => "確定して右・左・上へ動く",
    }
}

/// 「このアプリについて」の行。
const fn about(word: PaletteAboutWord) -> &'static str {
    match word {
        PaletteAboutWord::License => "使うのは自由・改変はクレジット必須",
        PaletteAboutWord::Distribution => "配布は無償・販売は禁止",
        PaletteAboutWord::Warranty => {
            "無保証（NeNe Ledger License 1.0・LicenseRef-NeNe-Ledger-1.0）"
        }
        PaletteAboutWord::Notices => "全文は LICENSE、部品の著作権表示は THIRD-PARTY-NOTICES.txt",
    }
}

/// 文字コードの問題の一覧の文。
const fn encoding(word: PaletteEncodingWord) -> &'static str {
    match word {
        PaletteEncodingWord::ScopeSave => "保存する編集セル",
        PaletteEncodingWord::ScopeExport => "書き出す表全体",
        PaletteEncodingWord::Counting => "検査中 · {0} セル確認 · Esc で中止",
        PaletteEncodingWord::NoIssues => "文字コードの問題は見つかりませんでした",
        PaletteEncodingWord::PageSummary => "{0}–{1} / {2} セル · 書けない {3} · 字が変わる {4}",
        PaletteEncodingWord::IssueUnrepresentable => "{0} 行 · {1} 列 · 書けない「{2}」U+{3}",
        PaletteEncodingWord::IssueRoundtrip => "{0} 行 · {1} 列 · 字が変わる「{2}」U+{3}",
        PaletteEncodingWord::FirstPage => "最初の100件へ",
        PaletteEncodingWord::PreviousPage => "前の100件へ",
        PaletteEncodingWord::NextPage => "次の100件へ",
        PaletteEncodingWord::LastPage => "最後の100件へ",
        PaletteEncodingWord::ContinueSave => "{0}の保存を続けますか（↑ ↓ · Enter 確定）",
        PaletteEncodingWord::ContinueExport => "{0}の書き出しを続けますか（↑ ↓ · Enter 確定）",
        PaletteEncodingWord::InHeader => "{0} · 見出し {1} 行・{2} 列",
        PaletteEncodingWord::InTable => "{0} · 表 {1} 行・{2} 列",
    }
}

/// 文字コードの問題の字の、置き換えの候補の案内。
const fn repair(word: PaletteRepairWord) -> &'static str {
    match word {
        PaletteRepairWord::Readback => "置換候補「{0}」U+{1} · 読み戻し",
        PaletteRepairWord::Mapping => "置換候補「{0}」U+{1} · 写像差",
        PaletteRepairWord::NoCandidate => "置換候補なし",
        PaletteRepairWord::DifferentCharacter => "別の文字です。同じ意味かは確認してください",
        PaletteRepairWord::KeepWithUtf8 => "元の字を保つには UTF-8 で別形式書き出し",
        PaletteRepairWord::ReceiverDiffers => "受け取り側による文字の違いに注意してください",
        PaletteRepairWord::FirstOnly => "最初の問題文字のみ。直した後も保存前に再検査",
        PaletteRepairWord::CopyCandidate => "Ctrl+C は候補コピー · 編集・検索置換は Esc 後",
        PaletteRepairWord::MoveOnly => "Enter は移動のみ。編集・検索置換は Esc 後に",
    }
}

/// 構造の問題の一覧の文。
const fn structure(word: PaletteStructureWord) -> &'static str {
    match word {
        PaletteStructureWord::Columns => "列の数が見出しと違う",
        PaletteStructureWord::UnclosedQuote => "引用符が閉じていない",
        PaletteStructureWord::InvalidEncoding => "文字コードで読めないバイト",
        PaletteStructureWord::TrailingQuote => "閉じた引用符の後ろに文字がある",
        PaletteStructureWord::Unasked => "索引ができたら構造を検査します",
        PaletteStructureWord::Counting => "構造を検査しています…",
        PaletteStructureWord::Stale => "ファイルが外から変わりました。F5 で読み直してください",
        PaletteStructureWord::Failed => "構造を検査できませんでした。読み直して再試行してください",
        PaletteStructureWord::Edited => "未保存の変更があります。保存後に構造を検査し直します",
        PaletteStructureWord::PartialUnknown => "検査は一部のみ · 見出しの列数が不明で未比較",
        PaletteStructureWord::PartialUnknownSkipped => {
            "検査は一部のみ · 見出しの列数が不明で未比較 · 未読 {0} 行"
        }
        PaletteStructureWord::PartialLong => {
            "検査は一部のみ · 長い行 {0} 件は全体を読み取れていません"
        }
        PaletteStructureWord::NoProblems => "構造の問題は見つかりませんでした",
        PaletteStructureWord::Keys => "Enter で最初の行へ · F8 / Shift+F8 で同じ種類の次 / 前へ",
    }
}
