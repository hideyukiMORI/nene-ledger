# 機能の一覧 — NeNe Ledger

> Status: normative（規範）/ 2026-10-22 初版（Issue #4・[ADR 0008](adr/0008-cover-all-features-in-phases.md)）。Issue #6 で窓・表示言語・配色を足した
> **何を作るかの細目の正本。** 大きな約束は [SPECIFICATION.md](../SPECIFICATION.md) の FR にあり、ここの各機能はどれか 1 つの FR に属する。
> 起こした経緯と出典は [docs/research/](research/2026-10-22-feature-catalog.md)（Issue #3）。
> 🔴 本書の `Issue #N`（#1〜#68）は公開前のローカル履歴の番号（[ADR 0021](adr/0021-public-repository-on-github.md)）。証拠は [gate-proofs](quality/gate-proofs.md) の節と [benchmarks](quality/benchmarks.md) の節で引く。

## 0. 読み方

- **番号**（`OPEN-01` など）は一度付けたら変えない。消すときは行を残して状態を「取り下げ」にする
- **フェーズ**: 1 = 約束の芯（無いと SPECIFICATION の約束が成り立たない）/ 2 = 初版に続けて入れる / 3 = 後の版 / — = やらない（第 25 節）
- **状態**: `未着手` / `実装済み` / `確認済み` / `取り下げ` / `やらない`。取り下げた行は、機能の文に行き先を書く
  - 🔴 **`確認済み` は、テストか実測の記録（gate-proofs・性能の記録・実機の確認）を名指しできるものだけ。** 書いてあるから動く、とは書かない（QLT-013 / QLT-014）
  - 「全部カバーした」は、フェーズ 1〜3 の全行が `確認済み` になったときだけ言う
- **競合**: Issue #3 の調査で、競合で持つものの多さ（多 / 一部 / 少 / 無）。無は差別化の候補
- **根拠**: research の文書の項目（文献・速さ・競合・要望・討議）か ADR
- FR-022（Windows と X11 で同じ振る舞い）は全機能にかかる横断の約束で、専属の行を持たない

| フェーズ | 件数 |
| --- | --- |
| 1 | 124 |
| 2 | 72 |
| 3 | 26 |
| — | 1 |
| 合計（取り下げ 2 を除く） | 223 |

## 1. 開く・方言・文字コード（OPEN）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| OPEN-01 | 区切り文字の判別（`,` タブ `;` `\|` `^` ほか）と手動の指定 | 1 | 確認済み | FR-001 | 多 | 文献・落とし穴 1・判別（`,` タブ `;` `\|` `^`）は Issue #10・#23、Pollock で正しく読めた率は benchmarks 第 1 節（Issue #24・#25）。手動の指定はパレットの「区切りを選んで開き直す…」（Issue #52・gate-proofs 第 39 節。カンマ・タブ・セミコロン・縦棒・空白・`^`・コロン）。Windows は Issue #59（gate-proofs 第 46 節）。任意の字は、区切りの段で英数字でない字を 1 つ打つ（Issue #67・gate-proofs 第 49 節）。施主の Windows の実機で `~` を確かめた（gate-proofs 第 99 節） |
| OPEN-02 | 判別の候補を確信度とプレビュー付きで示し、すぐ選び直せる | 1 | 確認済み | FR-001 | 少 | 文献・CleverCSV・候補（点数の順）と確信の有無は core の判別（Issue #10・#23）。読み方の候補をその場で試して選び直すのは Issue #52（gate-proofs 第 39 節）。候補を点数と列の数つきで並べて試し、開き直す段（パレットの「判別の候補から選んで開き直す…」）と、確信が無いときの状態の行の知らせは GitHub Issue #3（gate-proofs 第 52 節）。施主の Windows の実機で確かめた（gate-proofs 第 96 節）。確信の判じ方は GitHub Issue #24 で直した（引用の逃がし方だけが違う候補は競わない・点の下限 200・空や 1 列のファイルでは知らせない） |
| OPEN-03 | 任意の文字・複数文字の区切り | 2 | 未着手 | FR-001 | 一部 | 競合・Delimit / EmEditor |
| OPEN-04 | 固定幅のテキストを開く | 3 | 未着手 | FR-001 | 一部 | 競合・LibreOffice / Delimit |
| OPEN-05 | 引用符の流派（`""` の二重・`\` のエスケープ・引用符なし・シングルクォート）の判別と指定 | 1 | 確認済み | FR-001 | 少 | 文献・落とし穴 3・判別の候補は `""`・引用の中の `\`・引用なしの `\` のエスケープ・引用符なし・シングルクォート（Issue #9・#10・#23）。指定はパレットの「引用符の扱いを選んで開き直す…」（Issue #52・gate-proofs 第 39 節）。Windows は Issue #59（gate-proofs 第 46 節）。引用符の字（シングルクォート）を選ぶことと、状態の行に引用の扱いを出すこと（既定でないときだけ）は Issue #68（gate-proofs 第 50 節・施主の Windows の実機で確かめた・gate-proofs 第 96 節）。引用の中に区切りが無くても `\` のエスケープを選ぶのは Issue #60（閉じた引用符の後ろに文字が続いたセルを減点・core のテスト・Pollock の点は変わらず） |
| OPEN-06 | TSV の 3 流派（CSV と同じ引用・バックスラッシュのエスケープ・エスケープなし） | 1 | 確認済み | FR-001 | 少 | 文献・IANA TSV・3 流派の切り方は core のテスト（Issue #9 の `tsv_with_csv_style_quotes` など 3 つ）で、判別の候補にも入っている（Issue #10）。窓では UTF-16LE のタブ区切り（gate-proofs 第 27 節）。Windows は Issue #59（gate-proofs 第 46 節）。流派を見分ける判別は Issue #66 のテスト（core の `tsv_with_csv_style_quotes_is_read_with_doubled_quotes`・`tsv_with_escaped_tabs_is_read_with_backslash_escapes`・`tsv_with_stray_quotes_is_read_without_quoting`。逃がした区切りの無い `\t` の字は値を変えずに読む: `backslash_letters_without_an_escaped_delimiter_keep_their_bytes`）。指定は OPEN-05 |
| OPEN-07 | 引用符の中の改行・区切り・`""` を正しく読む（RFC 4180） | 1 | 確認済み | FR-001 | 多 | 文献・RFC 4180・切り方の正本は core の参照実装（Issue #9）。scan の索引と範囲の取り出しは、塊をまたぐ引用の中の改行を乱数の入力で参照実装と突き合わせた（Issue #11・#13）。窓では引用の中の区切り・`""`・改行（¶）を見た（gate-proofs 第 13 節）。Pollock は benchmarks 第 1 節。Windows は Issue #59（gate-proofs 第 46 節） |
| OPEN-08 | 改行（CRLF / LF / CR）の判別と、混在の検出・報告 | 1 | 確認済み | FR-002 | 一部 | 文献・落とし穴 5・要望・経理・改行の内訳と混在は判別の標本（先頭 64 KiB）で数え（Issue #10）、状態の行に「改行が混在（CRLF n · LF n · CR n）」と出す（Issue #29・status_line のテスト）。ファイル全体での混在は GitHub Issue #128 で、索引を作る仕事が引用の外のレコードの改行を数え（参照実装の `Record::terminator` と同じことを scan の無作為のテストで固定）、作り終えたら状態の行をその数に替える（Xvfb・gate-proofs 第 72 節）。施主の Windows の実機で混在の知らせを確かめた（gate-proofs 第 96 節）。混ざった所へ飛ぶことはまだ。改行をCRLFまたはLFにそろえて別ファイルへ書き出すことはSAVE-03で実装・確認済み（ADR 0036・gate-proofs 第105節） |
| OPEN-09 | 文字コードの判別（UTF-8・BOM・UTF-16LE/BE・CP932・JIS の Shift_JIS・EUC-JP・Latin-1 / CP1252） | 1 | 未着手 | FR-002 | 一部 | 文献・落とし穴 11〜15・判別は Issue #17、復号は #18、CP932 の 2 バイト目と重なる区切りは #35（gate-proofs 第 26 節）、UTF-16 は #36（第 27 節）。JIS の Shift_JIS は #1346 で手動選択、同じバイト列から作成意図の自動判定はしない。確信がない文字コードの通知と既存試読への案内は GitHub #633（gate-proofs 第132節）。UTF-8/BOM/CP932の限定12標本は GitHub #635（benchmarks 第30節）、全体の精度確認ではない。人工の64 KiB境界76件中65件一致（benchmarks 第55節・#919）から、先頭だけでは手掛かりがないとき末尾も調べ、76件一致（#1382・第109節）。中間だけにある字は見逃し得る。初回の表示で復号できない字があれば選び直しを案内する（gate-proofs 第257節）。 |
| OPEN-10 | 別の文字コード・方言で開き直す（一瞬で） | 1 | 確認済み | FR-001 | 一部 | 討議 F・読めないバイトを返す復号はある（Issue #18）。文字コード・区切り・引用符の扱い・見出しの行を選び、先頭をその場で試してから開き直す（索引を作り直す）のは Issue #52（gate-proofs 第 39 節）。Windows は Issue #59（gate-proofs 第 46 節） |
| OPEN-11 | 見出しの有無の判別・見出しの行数・読み飛ばす行数の指定 | 1 | 確認済み | FR-001 | 一部 | 文献・落とし穴 9・見出しの有無の推定（Issue #10）、前書きの行の判別（Issue #25・benchmarks の「Issue #25 の後」。実データの表題の行・右の空の列・段の見出しは GitHub Issue #15・benchmarks 第 2 節）、見出しの行の固定（Issue #26）、見出しの行の指定はパレットの「見出しの行を選ぶ…」（Issue #52）。見出しの行より上の前書きの行は、字と行番号を薄く描いて区別し、開いたときのカーソルはデータの 1 行目に置く（施主の判断 2026-11-08・GitHub Issue #273・application のテスト `preamble_rows_are_faded_and_the_cursor_starts_on_data`・Xvfb で確かめた）。読み飛ばす行は、見出しの行を選べばその上が前書きになる。見出しの行の数は「見出しの行を選ぶ…」で 1〜3 行を選べ、全部上に固定し、列の名前は各行の値を「 / 」でつなぐ（施主の判断 2026-11-08・ADR 0034・GitHub Issue #277・application のテスト `every_header_row_is_frozen_and_left_out_of_the_body`・`column_names_join_the_header_rows_with_a_slash`、app のテスト `every_header_row_is_left_out_of_the_count`・Xvfb で確かめ、施主の Windows の実機で 2 行の見出しを確かめた・gate-proofs 第 98 節）。前書きを薄く見せることも施主の Windows の実機で確かめた（第 99 節） |
| OPEN-12 | コメント行（`#` など）の指定。既定は無効 | 2 | 未着手 | FR-001 | 少 | 文献・落とし穴 10 |
| OPEN-13 | Excel の `sep=;` の行を方言の情報として読む | 2 | 未着手 | FR-001 | 少 | 文献・落とし穴 23 |
| OPEN-14 | 列数のそろわない行（不足・超過）を壊さず読む | 1 | 確認済み | FR-003 | 一部 | 文献・落とし穴 6・行の形は Issue #9。足りないセルは「セルが無い」の色で空のセルと分け（Issue #19・gate-proofs 第 13 節）、列の多い行が来たらその列を足す（Issue #26 のテスト）。Windows は Issue #59（gate-proofs 第 46 節）。2026-11-09：列の数が見出しと違う行の番号に注意の色と帯・詳細ペインに数（GitHub Issue #317）・範囲の集計に「列の数が違う行 n を含む」（#329）。Xvfb で確かめた。Windows は exe の自動操作で、行番号の注意の色・市松・状態の行の数・F8 で次の行へを確かめた（2026-11-16・gate-proofs 第 104 節）。施主の実機の確認はまだ |
| OPEN-15 | 壊れた行（閉じていない引用符など）を元のバイト列で隔離して示し、そこへ飛べる | 1 | 実装済み | FR-023 | 少 | 討議 G・要望・DuckDB・ADR 0018・閉じない引用符の位置を覚えて（Issue #15）状態の行で知らせる（Issue #21・#23、gate-proofs 第 14・16 節）。GitHub Issue #511（ADR 0018 の決定 2・3 の画面の側）：状態の行は「n バイト目の引用符が閉じていません（最後の行）」と言う（規則の正本では終わりまでが 1 つのセルなので、必ず最後の行にあり、Ctrl+End で行ける）。パレットの「閉じない引用符の読み方を選んで開き直す…」で `閉じない引用符を文字として読む` を選ぶと、同じ窓で索引を作り直して読み直す（黙っては読み直さない・FR-023）。文字として読んでいる間は、状態の行に「n バイト目の閉じない引用符を文字として読んでいます」と読み方の「閉じない引用符は文字」を出す。読み方を変えても原本は変えず、1 つのセルを直した保存は壊れた行のバイト列をそのまま残す（application の `the_unclosed_quote_reading_is_applied_and_kept_by_other_choices`・`an_unclosed_quote_read_as_text_says_so_instead_of_pointing_at_the_last_row`・`the_format_line_says_when_unclosed_quotes_are_read_as_text`。規則と状態機械の一致は scan の `index_builder`・`record_starts` のテスト）。X11（Xvfb）と Windows の exe の自動操作で、開く → 知らせ → 読み直す → 1 セル直して保存 → ファイルの中身を確かめた（gate-proofs 第 103 節）。壊れた所へ飛ぶのは GitHub Issue #519：索引が閉じなかった引用符のあるレコードの番号も覚え（scan の `IndexBuilder`・参照実装と突き合わせるテスト）、状態の行は「3 行目の引用符が閉じていません（27 バイト目）」「3 行目の閉じない引用符を文字として読んでいます」と行で言い、パレットの「閉じていない引用符の行へ飛ぶ」でその行へ飛ぶ（application の `the_palette_jumps_to_the_row_of_the_unclosed_quote`・`an_unclosed_quote_is_named_by_its_row_when_the_index_knows_it`・X11 と Windows の exe で確かめた・gate-proofs 第 103 節の追記）。GitHub Issue #558 / #560：問題の一覧から移動し、元の1レコードを詳細ペインで直す経路を実装（VALD-01・EDIT-14・ADR 0038、gate-proofs 第109・110節）。別の隔離表は受理済みADRに従い作らない。Windows画面での元の行編集・Undo / Redo・保存・複数行への分割は GitHub Issue #596 で確認（gate-proofs 第110節の追記）。GitHub Issue #616（ADR0042・gate-proofs 第142節）：明示確定した読み方を同じ場所・同じ原本の印でだけ次回復元し、自分の保存成功後だけ印を継承する。プレビュー/取消/失敗/書き出しでは記憶を変えず、外部更新では通常判別と通知へ戻る。両OSの対象テストとGUI自動操作で確認。施主自身の実機操作確認はまだなので状態は変えない |
| OPEN-16 | 1 ファイルの中の複数の表（空行のブロック）の検出 | 2 | 未着手 | FR-001 | 無 | 文献・Pollock |
| OPEN-17 | 判別に読む量とセルの長さに上限（病的な入力で固まらない） | 1 | 確認済み | FR-001 | 無 | 文献・セキュリティ・方言は先頭64 KiB、文字コードは必要時に末尾も最大64 KiB（#10・#1382、benchmarks 第109節）。範囲の取り出しは 1 レコード 1 MiB で切り詰め、巨大なレコードの所で止まる（Issue #13・#23。約 300 MB の閉じない引用符でも最初の画面がすぐ出た: gate-proofs 第 16 節）。Windows は Issue #59（gate-proofs 第 46 節）・約 300 MB。切り詰めたことは詳細ペインの見出しの行（「1 MiB で切り詰め（行の全体 2.0 MiB）」）・コピーの知らせ・`--dump` の標準エラーで示す（ADR 0018 の決定 2・GitHub Issue #36・gate-proofs 第 56 節） |
| OPEN-18 | gzip / zstd の圧縮ファイルをそのまま開く | 3 | 未着手 | FR-001 | 少 | 要望・DuckDB |
| OPEN-19 | 方言の設定をファイルごとに覚える・規則で自動適用 | 2 | 未着手 | FR-001 | 少 | 競合・SmoothCSV / EmEditor |
| OPEN-20 | 方言を CSVW / Frictionless のメタデータとして読み書き（ADR 0008） | 2 | 未着手 | FR-001 | 無 | 文献・CSVW / Frictionless |
| OPEN-21 | 小数点の記号・桁区切りの地域差の設定（数として見るときだけ） | 2 | 未着手 | FR-001 | 少 | 文献・落とし穴 2・要望・GIS |

## 2. 勝手に変えない・往復の保全（KEEP）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| KEEP-01 | セルは文字列のまま。型を推し量らない（先頭の 0・日付に見える値・長い数字・指数表記） | 1 | 確認済み | FR-003 | 一部 | 要望 1・文献・遺伝子名・値は文字列のまま見せる（gate-proofs 第 13 節の `00123`・`1.20E+03`、第 27 節の `0012`）。コピー（Issue #30）と集計（Issue #42）も値を変えない。Windows は Issue #59（gate-proofs 第 46 節）。日付に見える値・遺伝子名・16 進・前後の空白などの見本は Issue #65 のテスト（app の `values_that_look_like_dates_numbers_or_genes_are_kept_as_text`・`…_written_back_unchanged`、application の `…_drawn_as_they_are`） |
| KEEP-02 | 読んで何も変えずに保存すると、バイト単位で同じファイル | 1 | 確認済み | FR-003 | 少 | 文献・全体の原則。保存の経路（store）と `--resave` の往復の実測は GitHub Issue #58（benchmarks 第 4 節）。画面からの保存（Ctrl+S）は GitHub Issue #71 から入り、2026-11-06 の #130 で書き方を一時ファイルに直に流す形に替えた後も、実データ 382 ファイルの写しの `--resave` は元と違う 0（PR #131 のコメント）。2026-11-16 に Windows の exe（NTFS の上）で Pollock 2,290 と実データ 381 の `--resave` の往復を測り、失敗 0・元と違う 0・残った一時ファイル 0（benchmarks 第 20 節・GitHub Issue #500）。同じ日の Linux も同じ結果 |
| KEEP-03 | 触っていない行（目標はセル）は、保存で元のバイト列のまま | 1 | 確認済み | FR-003 | 少 | 要望・SmoothCSV / 討議 B・書き換えた行の触っていないセル・触っていない行・足し消しした行の前後は原本のバイト列を写す（application の `random_edits_change_only_the_edited_cells`・`random_row_insertions_and_removals_keep_the_other_rows_byte_for_byte`・`random_column_changes_rebuild_rows_with_the_same_values`・`untouched_cells_keep_bom_quotes_blanks_spaces_and_the_missing_end`・GitHub Issue #138）。1 GB で列を足した保存のバイト列は期待と `cmp` で一致（benchmarks 第 5 節）。合成ルートの保存の経路で 1 つのセルだけを直し、ほかのバイトが変わらないことを Linux と Windows の上で確かめた（app の `an_edited_cell_keeps_every_other_byte_of_a_tricky_file`・`make test-windows`・GitHub Issue #500・benchmarks 第 20 節） |
| KEEP-04 | BOM の有無・最終行の改行の有無・末尾の区切りを保つ | 1 | 確認済み | FR-003 | 少 | 文献・落とし穴 7 / 11・BOM・最後の行の改行の無さ・末尾の区切りは、書き換えた行でも列を足して組み立て直しても保つ（application の `untouched_cells_keep_bom_quotes_blanks_spaces_and_the_missing_end`・最初の行を消しても BOM は残るテスト・`rows_added_after_an_unterminated_last_row_start_on_a_new_line`・GitHub Issue #138）。BOM・末尾の区切り・最後の行の改行の無さを持つファイルの 1 つのセルを直した保存は、Linux と Windows の上でほかのバイトを変えない（app の `an_edited_cell_keeps_every_other_byte_of_a_tricky_file`・GitHub Issue #500・benchmarks 第 20 節） |
| KEEP-05 | 「空のセル」と「セルが無い」、引用符つきの空と無しの空を区別して保つ | 1 | 確認済み | FR-003 | 無 | 文献・落とし穴 6 / 26。例外：列の数が足りない行のセルの無い所に書くと、間の列は空のセルで埋める（ADR 0024 の施主の判断 4・5・GitHub Issue #83）・保存では引用符つきの空（`""`）と無しの空・短い行のセルの無い所を保つ（application の `untouched_cells_keep_bom_quotes_blanks_spaces_and_the_missing_end`・GitHub Issue #138）。表の中で「空のセル」と「セルが無い」を区別するのは core の `CellValue`（RS-004）。引用符つきの空と無しの空・列の足りない行は、1 つのセルを直した保存でもそのまま（app の `an_edited_cell_keeps_every_other_byte_of_a_tricky_file`・Linux と Windows の上・GitHub Issue #500）  GitHub Issue #719：行分割で追加した短行の末尾欠落を、後続の列操作後も保存/Exportで保持する。両OS各56固有対象とDocumentのUndo/Redoで確認（gate174）。  GitHub Issue #721：追加短行を列操作後に読み直す表示幅も保存と同じ投影を使い、追加空列と欠落の詳細を区別。両OS各42対象で確認（gate175）。  GitHub Issue #723：編集した空行をCR終端行の直後へ移動する通常CSVの6条件で、保存byteと3行保持を両OSで照合（gate176）。。GitHub Issue #725で追加行投影の意味を保ったまま幅探索/割当てを削減（gate177/bench49） |
| KEEP-06 | 見出しの重複・空を許し、勝手に改名しない（列は番号で指す） | 1 | 確認済み | FR-003 | 無 | 文献・落とし穴 8・見出しは原本のレコードのまま出し、列は位置で扱う（Issue #26・#48）。重複・空の見出しは Issue #61 のテスト（app の `duplicate_and_empty_headers_are_kept_as_they_are`・application の `duplicate_and_empty_headers_are_drawn_as_they_are_and_pointed_by_position`。2 つめの同じ名前の見出しを押すとその位置の列が選ばれ、コピーもその列） |
| KEEP-07 | 前後の空白を保つ（削るのは明示の操作） | 1 | 確認済み | FR-003 | 一部 | 文献・落とし穴 25・前後の空白は見せるときも保存でも削らない（app の `values_that_look_like_dates_numbers_or_genes_are_kept_as_text` の ` 7 `・application の `untouched_cells_keep_bom_quotes_blanks_spaces_and_the_missing_end` の ` a `・`" q "`・GitHub Issue #138）。明示の操作は XFRM-03（#1284）。1 つのセルを直した保存でも、ほかのセルの前後の空白はそのまま（app の `an_edited_cell_keeps_every_other_byte_of_a_tricky_file`・Linux と Windows の上・GitHub Issue #500） |
| KEEP-08 | 列ごとの「見方」（文字列 / 数 / 日付）は比較・統計・表示だけに効き、保存に効かない。読める率を示して提案するが自動で適用しない | 1 | 確認済み | FR-009 | 無 | 討議 A・文献・CSVW。数値の読み取り率、数と日付の読み取り可否の抽出は #1150（gate-proofs §369）。v1.4.0 は #1152 で並べ替え前に表示行の数・日付の割合を比較（§370）。開いている表で `:as 2 num` などにより列ごとの既定を保持し、比較方法を省いた並べ替え・絞り込みに適用（§395–396）。列要約の見方と日時の上下端・抽出は §397–398 |

## 3. 巨大なファイルと速さ（BIG）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| BIG-01 | 大きさに依らず最初の画面がすぐ出る（先頭を切るだけ） | 1 | 確認済み | FR-004 | 一部 | 速さ・EmEditor / CSView・索引を待たずに先頭を出す（Issue #20）。巨大なレコードの所で止まる（Issue #23・gate-proofs 第 16 節の約 300 MB）。止まるのは索引がその後ろを数えていないときだけで、作り終えた索引があれば 1 MiB を超えるレコードは切り詰めて後ろも返す（GitHub Issue #13・scan の `the_records_after_a_long_closed_cell_are_returned`・`without_the_index_a_long_record_stops_the_window_at_the_limit`・`an_unclosed_quote_to_the_end_stops_at_the_limit_even_with_the_index`）。100 万行でも動く（第 36 節）。Windows は Issue #59（gate-proofs 第 46 節）・100 万行と約 300 MB。最初の画面は 91 MB でも 954 MB でも、窓が 0.04〜0.05 s・表の字が 0.10〜0.11 s で出る（release・Xvfb・GitHub Issue #258・benchmarks 第 19 節）。比較相手との比べ（BIG-11）はまだ |
| BIG-02 | 行の索引を裏で作り、進み具合を見せる。作り終わる前から閲覧できる（編集は BIG-12・Issue #51） | 1 | 確認済み | FR-004 | 少 | 速さ・EmEditor・裏の索引と進み具合は Issue #21（gate-proofs 第 14 節）、作り終える前の閲覧は Issue #22。3.8 GB の索引を作っている途中に状態の行が `索引を作っています 8%` → `18%` と進み、その間も 1 画面下へが 9〜13 ms で応える（release・Xvfb・GitHub Issue #253・benchmarks 第 17 節）。作り終える前の編集は BIG-12 に分けた（Issue #51）。Windows の実機の時間は測っていない |
| BIG-03 | 見えている行と列だけを描く（行も列も） | 1 | 確認済み | FR-004 | 多 | 文献・落とし穴 24・見えている範囲だけを索引の目印から読み（Issue #22・gate-proofs 第 15 節）、窓の外の列は描かない（Issue #19・#26）。横の移動は Issue #28（第 19 節）。Windows は Issue #59（gate-proofs 第 46 節） |
| BIG-04 | メモリはファイルの大きさでなく索引に比例（閲覧。編集の差分は BIG-13・Issue #51） | 1 | 確認済み | FR-004 | 少 | 速さ・Modern の読み取り専用・まばらな索引（Issue #11）と、持ち越すのは状態だけ（Issue #13。256 MiB の閉じない引用符で最大常駐 3,784 KB を 1 回実測）。91 MB・954 MB・3.8 GB を開いて索引を作り終えた後の記憶は 17.6〜20.4 MB で、ファイルの大きさに依らない（release・Xvfb・GitHub Issue #253・benchmarks 第 17 節）。比較相手との記憶の比べ（BIG-11）はまだ。窓の行は見えている列の範囲だけを持ち、1 行に数百万セルのファイル（2 億セル）を開いた最大の常駐は 11.7 GB → 83 MB（GitHub Issue #22・#230・benchmarks 第 13・14 節）。差分は BIG-13 |
| BIG-05 | 巨大なファイルでも編集して保存できる（読み取り専用に落とさない） | 1 | 確認済み | FR-005 | 少 | 討議 B・速さ・空白 3。保存は一時ファイルに書いて置き換える 1 経路（ADR 0025）で、計画を記憶に持たずに流す（GitHub Issue #130・benchmarks 第 5 節）。931 MB・1,222 万行のファイルの 600 万行目のセルを直して保存し、違う行は直した行だけ（1 行ずつ比べた）・記憶の最大は 24 MB。X11（Xvfb）と Windows の exe の両方で確かめた（GitHub Issue #507・benchmarks 第 21 節） |
| BIG-06 | 重い処理はすべて裏で・進み具合・中止・画面は止めない | 1 | 未着手 | FR-010 | 一部 | 要望・ETL。行の絞り込み・並べ替え・要約の中止後に終了を待つ処理を改善（#1214、benchmarks §96）。全処理の確認は残る |
| BIG-07 | 記憶に入らない並べ替え・重複削除・集計は一時ファイルに逃がす | 1 | 未着手 | FR-013 | 少 | 速さ・qsv / EmEditor |
| BIG-08 | 数万列の横長のファイル | 1 | 確認済み | FR-004 | 少 | 文献・落とし穴 24・横は見えている列だけを描く（Issue #28）。窓の行も見えている列の範囲（＋余白）だけを持ち、横に動いて外に出たら読み直す（GitHub Issue #22・ADR 0033・benchmarks 第 14 節・gate-proofs 第 90 節）。20,000 列 × 200 行を開いた最大の常駐は 383 MB → 34 MB、行の終わりへ飛んでも値が出る（Xvfb）。行の終わりへ飛ぶキー（End）は、見せる最初の列を列の数の 2 乗の手間で探していたのを直し、20,000 列で 1.92 s → 0.12 s・50,000 列で 11.47 s → 0.27 s（GitHub Issue #236・benchmarks 第 15 節）。施主の Windows の実機で、20,000 列の行の終わりへ飛んで左右に動いても値が出ることを確かめた（gate-proofs 第 91 節・メモリの使用量は実機では見ていない） |
| BIG-09 | ファイルの一部（先頭 / 末尾 / 範囲 / 抜き取り）だけを開く・見る | 2 | 未着手 | FR-004 | 少 | 要望・研究 / qsv sample |
| BIG-10 | 操作ごとの応答 500 ms 以内を目標（対話の閾値） | 1 | 確認済み | FR-004 | 無 | 文献・Rahman 2020・1 GB・10 列の表で、移動・選択・パレット・詳細ペイン・直し始め・検索の欄の 17 の操作が、キーを押してから画面が変わるまで 7〜26 ms（Xvfb・GitHub Issue #251・benchmarks 第 16 節）。列全体を裏で数えている間も 12〜19 ms で応える。重い仕事は裏で動き進み具合を見せる（ADR 0014）。Windows の実機の時間は測っていない |
| BIG-11 | 速さの測定を公表（最初の画面・索引・集計・メモリの倍率・正しく読めた率。保存の往復は BIG-14、並べ替えと絞り込みは BIG-15・Issue #51） | 1 | 実装済み | FR-004 | 無 | 速さ・空白 1〜9・正しく読めた率は Pollock で記録した（Issue #24・#25、benchmarks 第 1 節）。初画面は benchmarks §6・19、索引・記憶は §17。GitHub #1354 で Windows の索引と列集計、入力バイト比、同じ30万行の DuckDB 集計を記録（§102）。同一条件の初画面の外部比較や xsv との比較は未了 |
| BIG-12 | 行の索引を作り終わる前から編集できる（BIG-02 から分けた） | 1 | 確認済み | FR-004 | 少 | 速さ・EmEditor・Issue #51。931 MB のファイルを開いてすぐ（索引 44%）にセルを直せ、索引を作っている途中の Ctrl+S でも保存でき、違う行は直した行だけ（X11 の Xvfb・GitHub Issue #507・benchmarks 第 21 節）。Windowsは GitHub Issue #609 で約3.8GBを開き、索引3%で編集確定、索引6%で保存中表示を確認。保存結果全体のSHA-256は1セルだけ変更した期待値と一致（benchmarks 第21節追記） |
| BIG-13 | 編集してもメモリは差分に比例（全体を記憶に読み込まない・BIG-04 から分けた） | 1 | 確認済み | FR-004 | 少 | 速さ・ADR 0005・Issue #51。931 MB のファイルで 2 つのセルを直して保存した後の記憶の最大は X11 で 23.8 MB・Windows の exe で 53 MB（GitHub Issue #507・benchmarks 第 21 節）。書き換えの数には比例する（100 万セルの貼り付けで約 650 MB・benchmarks 第 7 節・上限は ADR 0029 の決定 4） |
| BIG-14 | 保存の往復の時間を測って公表（BIG-11 から分けた） | 1 | 実装済み | FR-004 | 無 | 速さ・空白 3・Issue #51。保存の経路（store）と `--resave` の往復の実測は GitHub Issue #58（benchmarks 第 4 節）。画面からの保存は benchmarks 第 5 節（2026-11-06・1 GB でセル 1.04 s・行 0.99 s・列 18.23 s と記憶・GitHub Issue #130）。Windows の未編集保存は GitHub Issue #607（benchmarks 第24節）：954 MBの `--resave` を3回測定し中央値1.298 s、各回のSHA-256一致を確認。WindowsのGUIで1セル編集した保存はGitHub Issue #621（benchmarks 第25節）：同じ954 MBの専用コピーでCtrl+S送信から未保存印が消えるまで3回、中央値1.345 s、毎回1セル変更後の全体SHA-256一致。CLIとは測定区間が違うので性能比は示さない。同じCSVの未編集保存とqsvのCRLF再書出しは GitHub Issue #643（benchmarks 第31節）。バイト一致を確認した参考比較で、同期・置換の意味が違う。GUI編集保存の外部比較はまだ |
| BIG-15 | 並べ替えと絞り込みの時間を測って公表（BIG-11 から分けた） | 1 | 未着手 | FR-004 | 無 | 速さ・Issue #51。Windows 30万行の抽出・数値順・出力を qsv と比較（#1156、benchmarks §86）。DuckDB との同一入力の照合は #1216（benchmarks §97）。EmEditor は残る |

## 4. 表示（VIEW）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| VIEW-01 | 見出しの行と左の列の固定 | 1 | 確認済み | FR-026 | 多 | 競合・見出しの行の固定は Issue #26（gate-proofs 第 18 節）、見出しの無い表の列の番号の行は Issue #48（第 37 節）。左の列の固定（パレットの「カーソルの列まで左に固定する」「列の固定を外す」・配置と当たり判定は core の `TableLayout::with_frozen`・固定した列の幅は本体の 2/3 まで）は GitHub Issue #4（gate-proofs 第 53 節）。施主の Windows の実機で固定した列が残ること（gate-proofs 第 96 節）と、固定した後に狭い窓で右へ動いてから広げると間の列が戻ること（GitHub Issue #265 の直し・gate-proofs 第 97 節）を確かめた。見出しの扱いを利用者が選ぶこと（Issue #48 の残るリスク 1）はまだ |
| VIEW-02 | 列の幅のドラッグ・内容に合わせた自動の幅・列の順の入れ替え（表示だけ） | 1 | 確認済み | FR-024 | 多 | 競合・開いたときに決めてスクロールで変えない自動の幅は Issue #26。列の順の入れ替え（選んだ見出しのドラッグ）は Issue #49（gate-proofs 第 38 節）。幅のドラッグ（見出しの境目・3〜200 字・Esc で戻す・列を入れ替えても付いていく・パレットで元に戻す）は Issue #64（gate-proofs 第 48 節）。施主の Windows の実機で幅と順のドラッグを確かめた（gate-proofs 第 96 節）。2026-11-15：選んだ見出しのドラッグはファイルの並びごと移す動き（EDIT-03・GitHub Issue #490・施主の判断）に替えた。表示だけの入れ替えは Ctrl+Shift+PageUp / PageDown とパレット（`going_to_a_column_uses_the_original_column_number_after_reordering`） GitHub Issue #701：手動幅をColumnIdへ紐付け、ファイル順移動・Undo/Redo・保存後も保持。両OS19対象試験とWindows実窓の幅/保存値を確認（gate-proofs第165節）。 |
| VIEW-03 | 行と列の非表示 | 2 | 未着手 | FR-026 | 一部 | 競合・Modern / EmEditor。行は操作欄で選択・番号・範囲指定と個別・全件再表示（GitHub #1092、gate-proofs 第334・335・348節、並べ替え後も表示位置から区間を戻せる）。列は未着手 |
| VIEW-04 | セルの折り返しの切り替えと、行の高さ | 2 | 未着手 | FR-026 | 一部 | 競合・SmoothCSV |
| VIEW-05 | セルの中の改行・タブ・見えない文字（NBSP・ゼロ幅・全角空白・NUL）の可視化 | 1 | 確認済み | FR-026 | 少 | 要望・翻訳・文献・落とし穴 17・改行（¶）・タブ（→）・NUL を含む制御文字（·）は Issue #19（gate-proofs 第 13・27 節）、全角空白（□）・NBSP（␣）・ゼロ幅（¦）・行と段落の区切り（¶）は Issue #53（第 40 節）。表と詳細ペインの両方で、値は変えない。Windows の字体での印は Issue #59（gate-proofs 第 46 節）。印は字の色とセルの背景の中間の灰色で描く（背景はセルのまま・データの中の本物の `¶`・`→` は薄くしない・GitHub Issue #261・#269・application のテスト `mark_spans_cover_only_replaced_characters`・`invisible_character_marks_are_muted`・Xvfb で確かめた）。最初の行番号の字の色は施主の Windows の実機で薄さが分かりにくく（gate-proofs 第 96 節）、施主の判断（2026-11-08）で中間の灰色に替えた。施主の Windows の実機で、印が薄く本物の字と見分けられることを確かめた（gate-proofs 第 97 節） |
| VIEW-06 | 引用符の有無の表示（元のファイルでどう書かれていたか） | 2 | 未着手 | FR-026 | 少 | 競合・SmoothCSV |
| VIEW-07 | セルの詳細ペイン（長い値・改行・JSON の整形表示・文字数とバイト数） | 1 | 確認済み | FR-026 | 少 | 討議 K・要望・GIS・全文と文字数は Issue #31（gate-proofs 第 22 節）、拡大に合わせた行の数は Issue #38・#39（第 28 節）、ファイルの文字コードでのバイト数は Issue #59（core の `encoded_length`・`encoding_rs` との総当たりのテスト・gate-proofs 第 46 節）。JSON のオブジェクトか配列のセルは 2 字下げで整形して見せ、補助の行に「JSON（整形して表示）」と添える（値は変えない・切り詰めた値は整形しない・深さ 128・1 MiB まで・GitHub Issue #247・core の `json_layout`・application のテスト `the_pane_lays_out_a_json_cell`）。本文は 5 行なので、長い JSON は「〈あと N 行〉」。施主の Windows の実機で確かめた（gate-proofs 第 96 節） |
| VIEW-08 | 1 行をフォームで縦に見る・編集する（レコード表示） | 2 | 未着手 | FR-026 | 一部 | 競合・Ron's / SmoothCSV / Easy |
| VIEW-09 | 行の交互の色・列の色分け | 2 | 未着手 | FR-026 | 一部 | 競合・Rainbow / Modern |
| VIEW-10 | 数として見る列の右寄せ | 2 | 未着手 | FR-026 | 少 | 競合・Tad |
| VIEW-11 | テーマ（ライト / ダーク / 高コントラスト）・OS の明暗に従う → THEME-01〜04 と A11Y-02 に分けた | 1 | 取り下げ | FR-035 | 一部 | 要望 11・討議 I |
| VIEW-12 | ズーム（文字の大きさ） | 1 | 確認済み | FR-021 | 少 | 討議 I・Issue #37（表と詳細ペインの字・Ctrl+ホイール / Ctrl+0・ADR 0020。Ctrl++ / Ctrl+- は 2026-11-06 に行と列の足し消しへ譲った・GitHub Issue #103）。設定に残すのは Issue #40（第 29 節）。Windows は Issue #59（gate-proofs 第 46 節） |
| VIEW-13 | ステータスバーに方言（文字コード・BOM・区切り・改行・列数・行数）を常に表示 | 1 | 確認済み | FR-001 | 一部 | 要望・経理・Issue #29（gate-proofs 第 20 節。改行は判別の標本の内訳）。Windows は Issue #59（gate-proofs 第 46 節） |
| VIEW-14 | 選んだ範囲の件数・合計・平均をステータスバーに | 2 | 確認済み | FR-026 | 一部 | 競合・Excel 由来・Issue #42（gate-proofs 第 31 節・10 万行まではその場で）・Issue #43（第 32 節・超える範囲は裏で・進み具合・Esc で止める）・日本の業務の数の書き方（`1,234`・`▲100`・`(100)`・`¥1,000`・`１２３`・指数）を数として読む（GitHub Issue #41・core の `number_reading` の試験）。`%` は数でない。2026-11-09：書き方を読み替えて数にしたセルの数を添える「記号や指数を読んだ n」（GitHub Issue #319）。切り詰めた行を含む範囲は部分集計を出さず理由を示す（GitHub Issue #571・gate-proofs 第116節）。v1.3.0 の範囲集計に加え、v1.4.0 で単一列の対象と数値件数、編集と表示行の集計（GitHub #1082・#1084・#1086、gate-proofs 第329〜332節）。再選択・中止・列切替（#1071、§347） |
| VIEW-15 | 条件付きの強調（値の規則で色を付ける） | 3 | 未着手 | FR-026 | 少 | 要望・Excel から移る人 |
| VIEW-16 | 行番号は「表示の行」と「原本の物理的な行」の両方を出せる | 2 | 未着手 | FR-026 | 無 | 文献・落とし穴 4 |
| VIEW-17 | 列の幅に収まらない値は三点リーダー（`…`）で省略して描く（値は変えない・全文は詳細ペイン） | 1 | 確認済み | FR-026 | 多 | 施主 2026-11-05・GitHub Issue #7。ペルソナ EC は必須（商品説明が 1 行に並ぶと読めない）。折り返し（VIEW-04）とは別。application の `cell_display::fitted`（頭の部分だけを数える）と `values_wider_than_the_column_end_with_an_ellipsis`・gate-proofs 第 55 節（Xvfb・列の幅のドラッグで消える）。施主の Windows の実機で確かめた（gate-proofs 第 96 節） |
| VIEW-18 | カーソルの枠が前のセルから今のセルへ動いて見える（既定はオフ・行番号と列見出しの強調も一緒に滑る） | 2 | 実装済み | FR-026 | 無 | 施主 2026-12-13（NeNeNib のキャレットの動きに近い演出）・ADR 0045・GitHub Issue #860。パレットの「カーソルの枠の動きを切り替える」で入れる。時間は設定ファイルの `focus_motion_time`（既定 120 ミリ秒・40〜300）。Windows の「アニメーション効果」がオフなら動かさない。core・application・app のテストと、Xvfb・Windows の exe で途中の画面を見た（gate-proofs 第 233 節）。手で触った滑らかさは施主の実機の確認がまだ |

## 5. 移動・選択（NAV）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| NAV-01 | 行番号・セルへ飛ぶ・先頭 / 末尾へ一瞬で | 1 | 確認済み | FR-026 | 多 | 競合・先頭 / 末尾へ（Ctrl+Home / Ctrl+End）は Issue #22・#28。スクロールバー（つまみのドラッグ・溝の押し続け）は Issue #44（gate-proofs 第 33 節）。行の番号とセル（行,列）へ飛ぶのは Ctrl+G とパレットの「行へ飛ぶ…」（Issue #54・第 41 節）。Windows は Issue #59（gate-proofs 第 46 節）。2026-11-09：Ctrl+G の欄に表の範囲と、範囲の外の番号の注意（GitHub Issue #307） |
| NAV-02 | 矩形の選択・行全体・列全体・複数範囲の選択 | 1 | 確認済み | FR-026 | 多 | 競合・矩形の選択（キーと Shift+クリック）は Issue #28（gate-proofs 第 19 節）、ドラッグは Issue #45（第 34 節）、離れた範囲は Issue #46（第 35 節）、行全体・列全体は Issue #47・#48（第 36・37 節）。Windows は Issue #59（gate-proofs 第 46 節） |
| NAV-03 | ブックマーク（行に印を付けて行き来する・印の行だけ書き出す） | 2 | 未着手 | FR-026 | 少 | 競合・Delimit / Tablecruncher |
| NAV-04 | 列の一覧から列へ飛ぶ（数万列で） | 2 | 未着手 | FR-026 | 無 | 討議 |
| NAV-05 | 2 つのペインで同じファイルの別の場所を見る（分割表示） | 3 | 未着手 | FR-026 | 少 | 要望・ログ |
| NAV-06 | 取り込み先が返した失敗の一覧（DuckDB の `reject_errors`・BigQuery の errors など）の行番号を読んで、その行へ飛ぶ | 2 | 未着手 | FR-023 | 無 | GitHub Issue #8・ペルソナ ETL |
| NAV-07 | [Vim 操作](VIM.md)で表を移動・検索・置換 | 2 | 実装済み | FR-026 | 無 | GitHub Issue #800・gate-proofs 第 222 節、F1 の操作ガイドと練習 #841・第 225 節、初めての Vim #845・第 227 節、行番号と列見出しの印で跳ぶ（ADR 0044）#861・第 232 節、通常の操作ではパレットの「印を出して飛ぶ」#859・第 235 節 |

## 6. 編集（EDIT）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| EDIT-01 | セルの書き換え（セルの中で・詳細ペインで） | 1 | 確認済み | FR-005 | 多 | ADR 0026。表の上で直すこと（打ち始め・F2・確定して動く・やめる・書き換えを表と詳細ペインとコピーに重ねる）は GitHub Issue #69（application のテスト・gate-proofs 第 57 節）。画面からの保存は GitHub Issue #71。詳細ペインで直すこと（数式バーの形・セルからペインへ値はそのまま）は GitHub Issue #458（`the_pane_accepts_editing_like_a_formula_bar`・`clicking_the_pane_moves_typing_there_and_keeps_the_value`・施主の Windows の実機 2026-11-09）、押した所にカーソルと選択は #460〜#464（施主の実機 2026-11-09）。2026-11-15 に確認済みにした（GitHub Issue #484）。ダブルクリックで直し始めるのは GitHub Issue #120（gate-proofs 第 71 節）。施主の Windows の実機で、IME の確定・F2・Tab・Delete を確かめた（gate-proofs 第 60 節）。2026-11-09：編集中の長い文字列はセルを右へ広げる（#321）・書き換えたセルの左に保存まで緑の帯（#323・#331）。2026-11-15：詳細ペインのダブルクリックで語（同じ種類の字の続き）を選ぶ（GitHub Issue #466・application のテスト `double_clicking_the_pane_selects_the_word_under_the_pointer`・施主の Windows の実機で確かめた）。3 度押しで行を選ぶ（GitHub Issue #468・`triple_clicking_the_pane_selects_the_line`・Xvfb と施主の Windows の実機で確かめた）。本文の上のマウスのカーソルは I 字（GitHub Issue #472・`the_pointer_is_an_i_beam_over_the_pane_text`・施主の Windows の実機で確かめた）。直している欄（セルとペイン）の中の選んだ字の Ctrl+C・Ctrl+X（GitHub Issue #474・`copy_in_the_field_takes_the_selected_characters`・`cut_in_the_field_removes_the_selected_characters`・施主の Windows の実機で確かめた）。ペインで打っている間の IME の確定前の字の下線（GitHub Issue #476・`the_pane_underlines_the_characters_being_composed`・施主の Windows の実機で確かめた）。F6 で字を打つ先をセルと詳細ペインで替える（直していなければペインで直し始める・GitHub Issue #478・`f6_switches_where_the_characters_are_typed`・施主の Windows の実機で確かめた） |
| EDIT-02 | 複数セルへの一括の入力 | 1 | 確認済み | FR-005 | 一部 | 競合・Modern / SmoothCSV。範囲を選んで打ち、Ctrl+Enter で範囲のすべてのセルに書く（GitHub Issue #203・ADR 0029 の決定 6・貼り付けの「1 つの値は範囲を埋める」と同じ道で 1 手で戻る・X11 は Xvfb で確かめた）。施主の Windows の実機で、範囲に書けて 1 手で戻ることを確かめた（gate-proofs 第 91 節）。GitHub Issue #681で範囲入力にも既存64MiB入力上限を適用し、超過時の欄保持と境界を両OS試験で確認（gate-proofs第155節） |
| EDIT-03 | 行と列の挿入・削除・複製・移動（ドラッグも） | 1 | 確認済み | FR-005 | 多 | 競合・見え方と操作は ADR 0027。行の並び（GitHub Issue #87）・保存の計画（#91）・画面の読み出し（#93）・行を足す・消す・戻す（#95・パレットから・gate-proofs 第 63 節）。列の並びと保存（#97）・列を足す・消す・戻す（#99・パレットから・gate-proofs 第 64 節）。キーは Ctrl++ と Ctrl+-（#103・ADR 0020 の施主の判断）。行の複製はパレットの「行を複製する」（GitHub Issue #486・`duplicating_rows_adds_the_same_values_just_below_as_one_step`・Xvfb で確かめた）。列の複製はパレットの「列を複製する」（GitHub Issue #488・`duplicating_a_column_copies_every_value_just_to_the_right`・Xvfb で複製して保存した中身を確かめた・索引の後で 10 万行まで）。列の見出しのドラッグでファイルの並びごと移す（GitHub Issue #490・`dragging_a_selected_column_header_moves_the_column_in_the_file`）。行の行番号のドラッグでファイルの並びごと移す（GitHub Issue #492・`dragging_a_selected_row_number_moves_the_row_in_the_file`・Xvfb で移して保存した中身を確かめた）。施主の Windows の実機で、行と列の複製・ドラッグでの移動・保存した中身が画面と同じことを確かめた（2026-11-15・GitHub Issue #494） GitHub Issue #695：前書きと本文に跨る削除も見出しを守って一回Undo/Redoにし、編集値/追加行保持を両OSで確認（gate-proofs第162節）。 GitHub Issue #697：見出しを跨ぐ移動/複製で本体だけを扱い、130移動条件・編集/追加行・Undo/Redoを両OSで確認（gate-proofs第163節）。  GitHub Issue #713：未知の幅広行の末尾と欠落セルを複製・保存・書き出しで保持。両OS61対象試験、Windows実窓10,002行の保存byte一致（gate171/bench46）。  GitHub Issue #717：列複製は対象セルだけ借用し、追加行列/欠落/未知幅/履歴を両OS各11対象試験で確認（gate173・bench48）。 GitHub Issue #1497：Ctrl+Shift+Insert は列全体を選んでいれば右に列（Ctrl++ と同じ形・`control_shift_insert_adds_a_column_to_the_right_only_when_whole_columns_are_chosen`・両 OS のキーの試験）。施主の実機では未確認。 |
| EDIT-04 | 見出しの名前の変更 | 1 | 実装済み | FR-005 | 多 | 要望 10・施主の判断（2026-11-15）：見出しのダブルクリックでその場で直す ＋ パレット「列の名前を変える」。GitHub Issue #496：見出しのセル（境目でない所）のダブルクリックでそのセルを欄にし（名前の全部を選んである・見出しが 2〜3 行なら押した行）、パレットはカーソルの列の一番下の見出しの行を直す。Enter で確定（本体のカーソルは動かない）・Esc でやめる・Tab と Shift+Tab は確定して隣の列の名前へ・Ctrl+Z で戻る。見出しの無い表と読み取り専用では断って知らせる（application の `double_clicking_a_header_cell_renames_the_column_and_undo_takes_it_back`・`tab_goes_on_to_rename_the_next_column`・`the_palette_renames_the_bottom_header_row_of_the_cursor_column`・`renaming_is_refused_without_a_header_or_when_read_only`）。保存の後も直した名前が画面に残る（`a_renamed_header_stays_on_screen_after_saving`・前は列の複製で写した名前も保存したとたんに画面から消えていた）。欄の中で選んだ字に地を塗る（`the_selected_part_of_the_field_is_filled_and_a_renaming_field_sits_in_the_header`）。X11 は Xvfb で、ダブルクリックとパレットで直して保存したファイルの見出しの行だけが変わり（ほかの行はバイト列のまま）、保存 → Ctrl+Z → 保存で元のバイト列に戻ることを確かめた。Windows は exe の自動操作で、ダブルクリック・日本語の名前・Tab・Enter・保存したファイルを確かめた（gate-proofs 第 102 節）。施主の実機での確認（IME で打つ・見え）はまだなので `確認済み` にしない（QLT-013） |
| EDIT-05 | 下へ埋める（fill down）・空欄を上の値で埋める・連番 | 2 | 未着手 | FR-005 | 一部 | 要望・Miller / OpenRefine |
| EDIT-06 | 例から推し量る入力（Flash Fill） | 3 | 未着手 | FR-005 | 少 | 競合・EmEditor |
| EDIT-07 | 列の追加（式・連番・固定値・ID） | 2 | 未着手 | FR-005 | 一部 | 競合・Delimit / Modern |
| EDIT-08 | 列の結合と分割（区切り・正規表現・固定幅） | 1 | 実装済み | FR-011 | 多 | 競合・パレットの「列を分割する…」「列を結合する…」（ADR 0037・GitHub Issue #554）。分割は文字どおりの区切り・正規表現・固定幅（Tab で替える）で、見えている行の分け方を段の中で先に見せる。元の列は残し、すぐ右に列を足して書く（1 手・Ctrl+Z 1 回で戻る）。10 万行まで・足す列は 64 列まで。分割 → 同じ区切りで結合すると元に戻ることは core のテスト（乱数 3,000 回）、画面は Xvfb と Windows の exe の自動操作（gate-proofs 第 107 節）。施主の実機の確認はまだ  GitHub Issue #715：対象セルを借用し、対象外の巨大値の複製を除去。欠落/追加/編集値とUndo/Redoを両OS各30対象試験で確認（gate172・bench47）。 |
| EDIT-09 | 複数の値を含むセルを行に分ける・行をまとめる（explode / implode） | 2 | 未着手 | FR-005 | 少 | 要望・qsv / OpenRefine |
| EDIT-10 | セルの中の改行を安全に入力・編集 | 1 | 確認済み | FR-005 | 一部 | 要望・翻訳・Alt+Enter で欄の中に改行（GitHub Issue #69・gate-proofs 第 57 節）。保存でその行の終わり方に揃える規則は core（#56）。画面からの保存は GitHub Issue #71（core のテスト `line_breaks_follow_the_row`・欄の規則は `a_newline_character_is_a_line_break_inside_the_cell`）。Alt+Enter は施主の Windows の実機でも確かめた（gate-proofs 第 60 節） GitHub Issue #691：元CRLFを含む欄のコピー/貼付けで改行を増やさない。両OS対象試験とWindows実機3回往復で確認（gate-proofs第160節）。 |
| EDIT-11 | IME の確定前の文字列をセルの中に出す | 1 | 実装済み | FR-020 | 一部 | 討議・方式は ADR 0026（Windows は IMM32、X11 は当面の貼り付け）。欄の規則（確定前の文字列の差し込みと下線の範囲）は core の `text_edit`（GitHub Issue #65・core のテスト）。Windows の IMM32 の経路（組み立ての窓を消す・確定前の文字列をセルに描く・確定を欄に挿す・候補の窓をセルの左下に置く・表の上で打ち始めて編集に入る）は GitHub Issue #81（application のテスト）。施主の Windows の実機で 6 項目を確かめた（gate-proofs 第 61 節）。X11 の XIM は GitHub Issue #749：x11rb の上の自前のクライアントで、XIM サーバの確定を欄に挿し、サーバが確定前の文字列を寄こす形ではセルの中に下線つきで描き、寄こさない形ではサーバの窓を打ち始めるセルの左下に出させる。サーバが居ない・途中で居なくなったら keysym から打つ従来の経路に戻る（ui-x11 の `xim_` のテスト・Xvfb ＋ fcitx5 ＋ mozc の自動操作で 2 つの形・保存したバイト列・サーバの途中終了を確かめた・gate-proofs 第 187 節）。`UTF8_STRING` を話さないサーバとはつながず、従来の経路のまま（ADR 0026 の実装補足）。X11 を人の手で打つ確認と、Windows の 2026-12-03 の候補での再確認はまだなので `確認済み` にしない（QLT-013） |
| EDIT-12 | 入力の候補（同じ列の既存の値から） | 3 | 未着手 | FR-005 | 少 | 競合・Easy |
| EDIT-13 | 読み取り専用で開く（誤って変えない） | 1 | 確認済み | FR-005 | 一部 | 競合・パレットの「読み取り専用を切り替える」で読み取り専用にする / 外す。読み取り専用の間は表の値・行・列を変える操作（打つ・直す・消す・貼る・切り取る・Ctrl+Enter・置換・行と列の足し消し・Undo / Redo・保存・ダブルクリック・IME の確定）を止めて状態の行で知らせ、タイトルバーのファイル名の後ろに「（読み取り専用）」を出す（GitHub Issue #238・application のテスト `a_read_only_table_refuses_every_change_until_released`・Xvfb は gate-proofs 第 92 節）。Excel が開いているファイルを読み取り専用で開くことは FILE-04。施主の Windows の実機で確かめた（gate-proofs 第 94 節）。開くときに読み取り専用で開く指定（コマンドラインなど）はまだ |
| EDIT-14 | 隔離した壊れた行（OPEN-15）を元のバイト列のまま手で直し、読み直して列数が合うことを確かめる | 1 | 実装済み | FR-023 | 無 | GitHub Issue #560・ADR 0038 の決定 3〜5。パレット「この行を元の文字のまま直す」から詳細ペインへ原本の1レコードを復号して開き、引用符・区切り・改行を直す。セル数を逐次表示し、複数行への分割も一手のUndo。引用符だけの修正も保存し、他の行はバイトを保つ。同じ行の未保存編集・列変更、切り詰め、不正バイトは理由を示して開始しない。Linux / Windows の `raw_record_` と X11操作で確認（gate-proofs 第110節）。Windows画面でも列数表示・引用符修正・Undo/Redo・短い行への分割と保存バイトを確認（GitHub Issue #596）。IME・施主の手応えは未確認 |
| EDIT-15 | 新規作成（空の表から始め、保存のときに名前と方言を決める） | 1 | 実装済み | FR-005 | 多 | GitHub Issue #85（施主 2026-11-05「行や列を追加できないと、新規で作れない」・一覧の漏れ）。行と列を足す EDIT-03 と、名前を付けて保存 SAVE-11 と組。GitHub Issue #109 で `--new` から 1 行 × 3 列の新しい表を開けるようにし、#111 で Ctrl+S が名前を付けて保存になり、#113 で Ctrl+N とパレットから新しい窓で開けるようになった（ADR 0028。X11 は Xvfb で確かめた・gate-proofs 第 67〜69 節。Ctrl+N は施主の Windows の実機で確かめた・gate-proofs 第 86 節）。起動の入口は GitHub Issue #747 で、OSのファイル選択より前に新規/開くを選ぶ形へ更新（ADR 0028 決定1）。Windowsは選択したファイルを同じ窓で開き、取消は入口へ戻る。X11は新規のみで、ファイルは引数から開く。入口・入力遮断・読込失敗の復帰を両OSの対象試験とWindows/X11の画面で確認（gate-proofs 第186節）。施主の手応えは未確認なので `実装済み` のまま |
| EDIT-16 | 切り取りと貼り付け（Ctrl+X → Ctrl+V で、セル・行全体・列全体を動かす。貼るまでは元を消さず、点線の枠で示す） | 1 | 確認済み | FR-005 | 多 | GitHub Issue #105（施主 2026-11-06「カットペーストが欲しくなる」・一覧の漏れ）。GitHub Issue #149（ADR 0029 の決定 5・6）：Ctrl+X とパレットで点線の枠、この窓で貼ったら元を空のセルにして 1 手で戻る。行全体・列全体も値を動かす（並びは変えない）。Esc・直し始め・表を変える操作で枠は消える（gate-proofs 第 76 節）。行と列そのものを並びごと動かすのは EDIT-03（選んだ見出し・行番号のドラッグ・GitHub Issue #490・#492・確認済み）、範囲の枠のドラッグで値を動かすのは EDIT-17。施主の Windows の実機で切り取りと貼り付けを確かめた（gate-proofs 第 86 節）。重なる範囲への移動は `a_moved_range_that_overlaps_keeps_the_pasted_values`、断った貼り付けの後も枠が残ることは `undo_returns_to_the_pasted_corner_and_a_refused_paste_keeps_the_cut`（どちらも `make test-windows` で Windows の上でも通る）。2026-11-16 に確認済みにした（GitHub Issue #509） GitHub Issue #683：小さい重複矩形の移動・編集値・表示順変更とUndo/Redoを、両OSで1試験内3,364条件の参照表と照合（gate-proofs第156節）。 GitHub Issue #687：OSコピー失敗で入力欄の値/選択を保持し、表の切り取り枠を解除する。両OS対象試験とWindows実ロック失敗/再試行で確認（gate-proofs第158節）。 |
| EDIT-17 | 選んだ範囲の枠をドラッグして動かす・Ctrl+ドラッグで写す（セル・行全体・列全体） | 1 | 実装済み | FR-005 | 多 | GitHub Issue #105（施主 2026-11-06「ドラッグドロップが欲しくなる」・一覧の漏れ）。Excel の枠のドラッグ。行と列の見出しのドラッグでの移動は EDIT-03。GitHub Issue #498：選んだ範囲（1 つ）の枠の上（枠の線とその外の 2 画素）でカーソルが四方の矢印になり、押してドラッグすると落とす先を実線の枠で見せ、離すと値を動かす（切り取り → 貼り付けと同じ道：元は空のセル・落とした先は上書き・1 手で戻る・ADR 0029 の決定 5）。Ctrl を押して掴めば写す。OS のクリップボードは触らない。Esc でやめる。貼れなければ範囲を戻す。読み取り専用・直している間・保存の途中は掴めない（application の `dragging_the_frame_of_the_range_moves_its_values_as_one_step`・`dragging_the_frame_with_ctrl_copies_and_a_plain_click_on_it_selects`・`the_drop_target_is_framed_and_escape_or_the_same_place_does_nothing`・`a_refused_drop_restores_the_range_and_read_only_tables_have_no_frame_grip`）。X11 は Xvfb で、範囲・行全体を動かす・Ctrl で写す・保存したファイルの中身・戻して保存すると元のバイト列・Esc を確かめた。Windows は exe の自動操作で、範囲を選ぶ・枠を掴んで動かす・落とす先の枠・保存したファイルを確かめた（gate-proofs 第 102 節）。施主の実機での確認（カーソルの形・掴みやすさ・Ctrl で写す）はまだなので `確認済み` にしない（QLT-013）。Ctrl は掴むときに押していること（離すときではない）。上書きの前に尋ねない（Excel は尋ねる・ADR 0027 の決定 4 と同じく尋ねずに戻せる） |

## 7. 元に戻す・履歴・安全網（UNDO）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| UNDO-01 | 無制限の元に戻す / やり直す（一括の操作も 1 手で） | 1 | 確認済み | FR-006 | 多 | セルの書き換えの元に戻す・やり直す（Ctrl+Z・Ctrl+Y・Ctrl+Shift+Z・パレット）は GitHub Issue #75（application の `edit_history`・無作為の 500 列で全部戻すと差分が空・全部やり直すと元の差分）。保存の後も戻せる（触ったセルのファイルの値を保存した値に進める）。貼り付けの束（書き換え・足した行・足した列）を 1 手で戻すのは GitHub Issue #146（`EditStep::Batch`・ADR 0029 の決定 3）。置換の束は GitHub Issue #163（application のテスト `replacing_all_shows_the_count_first_and_undoes_in_one_step`）。施主の Windows の実機で、保存の後に戻すことも確かめた（gate-proofs 第 60 節） GitHub Issue #693：行挿入/削除/セル編集を混ぜた履歴を独立表と両OSで照合。1試験内4,736状態と64回のRedo拒否確認（gate-proofs第161節）。 GitHub Issue #699：列挿入/削除/移動/編集の6,272状態と新編集後のRedo拒否を両OSの参照表試験で照合（gate-proofs第164節）。 GitHub Issue #703：行列移動のUndo/Redo通知を行数/列数で表示。両OS対象試験とWindows実窓で確認（gate-proofs第166節）。 |
| UNDO-02 | 操作の履歴の一覧（何をしたか・どこまで戻すか選べる） | 2 | 未着手 | FR-006 | 少 | 文献・Wrangler |
| UNDO-03 | 未保存の変更の自動の退避と、落ちた後の復元（hot exit） | 2 | 未着手 | FR-006 | 少 | 競合・SmoothCSV |
| UNDO-04 | 保存の前の差分の確認（何行変わるか） | 2 | 未着手 | FR-006 | 無 | 討議 B |
| UNDO-05 | 保存のときに元のファイルのバックアップを残す（選べる） | 2 | 未着手 | FR-006 | 少 | 競合・SmoothCSV |

## 8. 検索・置換（FIND）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| FIND-01 | 検索（大文字小文字・セル全体の一致・列を限る・選択範囲を限る） | 1 | 未着手 | FR-008 | 多 | 競合。照合の規則（大文字小文字・セル全体・全角半角・ひらがなカタカナ・ADR 0030 の決定 3）と見えている値で照らすことは GitHub Issue #151（core `find_query`・application `find_scope`）。画面は GitHub Issue #152（Ctrl+F の探す段・Enter / F3 で次・Shift+Enter / Shift+F3 で前・端から回る知らせ・Alt+C / Alt+W・足した行も・gate-proofs 第 77 節）。欄が開いている間は見えている当たったセルと字に印を付ける（GitHub Issue #189・ADR 0030 の決定 7・gate-proofs 第 87 節）。条件は設定に残し、次の起動でも同じ条件で欄を開く（GitHub Issue #213）。当たった所の印は施主の Windows の実機で確かめた（gate-proofs 第 91 節）。列を限るのは GitHub Issue #411 で入った（列全体を選んで Ctrl+F・Ctrl+H を開くと、その列だけを探して置き換え、欄に「範囲：列名」と出し、表の印もその列だけ・application の `FindScope::within`・Xvfb で確かめた・Windows の実機はまだ）。選択範囲（矩形）を限るのは GitHub Issue #513：1 つの範囲で 2 つ以上のセルを選んで Ctrl+F・Ctrl+H を開くと、その行と列だけを探して置き換え、欄に「範囲：3〜5 行目 × city〜memo（2 列）」と出し、表の印もその範囲だけ（行は行の並びの区間＝行の同一性で限るので、足し消し・並べ替えた表でも選んだ行だけ・application の `find_and_replace_are_scoped_to_a_selected_block`・`a_row_span_covers_source_ranges_and_added_rows`）。X11（Xvfb）と Windows の exe の自動操作で、範囲の中だけを回って探すこと・全部の置換が範囲の 2 セルだけを変えること・保存したファイルを確かめた（2026-11-16・gate-proofs 第 104 節。列に限る #411 も同じ節で Windows の exe で確かめた）。範囲に限っているときは範囲のレコードだけを読み（GitHub Issue #534・`a_scoped_find_reads_only_the_records_of_its_range`）、欄を閉じた後に行や列の並びを変えたら限定を外す（GitHub Issue #536・`a_find_range_is_dropped_when_the_rows_are_rearranged`）。施主の実機の確認（#411 の列・#513 の範囲）はまだなので状態は変えない。2026-11-09（GitHub Issue #285 の見直し・専門家ペルソナの推し・施主の確認待ち）：当たりを箱の下に隠さない（#286・#300）・条件は名前を固定した札（#288）・見つからないことを欄の中で（#291）・知らせの色（#305） |
| FIND-02 | 置換（同じ条件・件数の事前表示・プレビュー） | 1 | 未着手 | FR-008 | 一部 | 競合・Modern。当たった所だけを元の字のまま置き換える規則は GitHub Issue #161（core `FindQuery::replaced`）。1 つずつと、件数を見せてから 1 手の束で書く全部の置換は GitHub Issue #163（Ctrl+Z 1 回で戻る・100 万セルまで）。画面は GitHub Issue #165（Ctrl+H の置換の段・Tab で欄を替える・Enter で 1 つ・Alt+A で全部・gate-proofs 第 78 節・benchmarks 第 9 節）。全部の置換の件数と確かめはパレットの中に出し、数えた当たりに印を付ける（GitHub Issue #189・gate-proofs 第 87 節）。プレビューの表（ADR 0030 でフェーズ 2）はまだ。2026-11-09（#285 の見直し・施主の確認待ち）：置換は名札付きの 2 欄（#287）・全部の置換の確かめに「前→後」の内訳と一部だけ変わる組（#289・#299） |
| FIND-03 | 正規表現 | 1 | 確認済み | FR-008 | 多 | 要望 5・競合。GitHub Issue #8（業務ペルソナ 5 人の洗い出し・`_work/reports/2026-11-05-nene-ledger-persona-needs.md`）でフェーズ 1 へ。照合と置換（`$1`・`${name}` は元の字で埋める）は GitHub Issue #171（core の `regex-automata`・ADR 0031）。画面の切り替え（Alt+R・読めない式の知らせ）は GitHub Issue #173（gate-proofs 第 81 節・1 GB の時間は benchmarks 第 10 節・普通の検索の 2.5 倍ほど）。施主の Windows の実機で検索と置換を確かめた（gate-proofs 第 86 節）。速い道は依存を足さない先探し（式から当たりの頭の字の並びを取り出す・GitHub Issue #223）で、1 GB の画面の検索が 4.2〜4.6 s → 1.6 s・全部の置換の数えが 6.8〜7.0 s → 1.7 s（benchmarks 第 12 節）。正規表現の検索も施主の Windows の実機で確かめた（954 MB で `R1222485\d$` が「１秒くらい？」〔伝聞〕・gate-proofs 第 91 節） |
| FIND-04 | 一致の件数・全一致の選択・一致した行だけを見る | 2 | 未着手 | FR-008 | 一部 | 競合・Modern / CSView |
| FIND-05 | 巨大なファイルでも裏で検索し、見つかった順に出す | 1 | 実装済み | FR-010 | 少 | 速さ。原本を塊ごとに照らして最初に当たった所で止まる畳み込みは GitHub Issue #151（`--find` で 1 GB の最後の行まで 9.1〜9.8 s・benchmarks 第 8 節）。画面からの裏の検索（進み具合・Esc で止める）は #152（1 GB の最後の行まで 9.2〜9.3 s）。GitHub Issue #157 で索引の目印で分けて並列に（8 スレッド・1.6〜1.8 s・benchmarks 第 8 節）。施主の Windows の実機で検索を確かめた（gate-proofs 第 86 節・小さなファイル）。GitHub Issue #602：Windows releaseの954 MB・約1,222万行で末尾一致・不一致・検索中の進捗・Esc中断を自動操作で確認。CLIの単一スレッド検索は各3回測定（benchmarks 第23節）。GUI並列検索の時間と施主の手応えは今回の測定に含めない。GitHub Issue #623：同じCSVでqsvとのCLI比較を追加（benchmarks 第26節）。末尾一致・不一致ともqsvの時間が短く、GUIや一般の照合性能へ拡張しない。GitHub Issue #629：分割前の除外で同じCSVのCLI末尾一致・不一致を短縮（benchmarks 第29節・gate-proofs 第130節）。GUI時間は未測定。GitHub Issue #631：先行除外後のWindows画面で末尾一致・不一致・Esc中断後の再検索を確認（gate-proofs 第131節） GitHub Issue #677：原本行の巨大編集値のセル内にも取消を接続。対象試験は両OS、取消/正常完了の費用はbenchmarks第40節。正規表現内部は残る。GitHub Issue #678：追加行と全部置換の確認文も取消可能な背景処理へ移し、古い要求の結果を拒否。gate-proofs第154節・benchmarks第41節。 GitHub Issue #685：構造変更保存で履歴を破棄しても世代は進め、保存前の検索/置換結果を拒否（gate-proofs第157節）。 |
| FIND-06 | 全角半角・ひらがなカタカナを同一視する検索（選べる） | 1 | 確認済み | FR-008 | 無 | 要望・日本。GitHub Issue #8（業務ペルソナ 5 人の洗い出し・`_work/reports/2026-11-05-nene-ledger-persona-needs.md`）でフェーズ 1 へ。照合の規則（全角半角は既定で区別しない・ひらがなカタカナは既定で区別する・ADR 0030 の決定 3）は core の `find_folding`（GitHub Issue #151・テスト `the_standard_ignores_case_and_width_and_keeps_kana_and_toggles_flip_one_each`）。画面で選ぶ切り替え（決定 3 の「パレットの切り替え」）は検索の欄の Alt+Z・Alt+K（GitHub Issue #199・gate-proofs 第 88 節・X11 は Xvfb で確かめた）。施主の Windows の実機で確かめた（gate-proofs 第 91 節） |
| FIND-07 | 複数のファイルをまたいだ検索 | 3 | 未着手 | FR-008 | 少 | — |

## 9. 並べ替え（SORT）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| SORT-01 | 複数キー・昇順 / 降順・安定 | 1 | 確認済み | FR-009 | 多 | 表本体に反映。GitHub Issue #826・ADR 0040・gate-proofs 第 217 節。一時ファイルへの退避は残る。#1174 の2列3300通りと5種の実ファイル出力（gate-proofs §381） |
| SORT-02 | 比較の方法を列ごとに: 文字列 / 数 / 日付 / 長さ / 自然順（`a2` < `a10`） | 1 | 確認済み | FR-009 | 一部（自然順は無） | 表本体に反映。GitHub Issue #826・ADR 0040・gate-proofs 第 217 節。一時ファイルへの退避は残る。#1174 の2列3300通りと5種の実ファイル出力（gate-proofs §381） |
| SORT-03 | 数や日付として読めない値の置き場（先頭 / 末尾）と件数 | 1 | 確認済み | FR-009 | 無 | 討議 A・ADR 0040 の決定 5（昇順でも降順でも末尾）。GitHub Issue #826 で読めない鍵がある行の数を状態の行に表示（gate-proofs 第 217 節）。#1174 の2列3300通りと5種の実ファイル出力（gate-proofs §381） |
| SORT-04 | 見えている順で保存するか、元の順で保存するか | 1 | 確認済み | FR-009 | 無 | 別ファイルへの全件元順・表示順は gate-proofs §343–344。通常保存は元順。全行の並べ替えを :apply-sort で保存順に反映（本文10万行まで。#1178・#1184、§383・386、ADR 0005・0040）。見出しの位置は固定 |
| SORT-05 | 範囲だけの並べ替え | 3 | 未着手 | FR-009 | 少 | 競合・Modern / Easy |
| SORT-06 | 日本語の並び（読みではなく文字コード順 / Unicode 照合順の選択） | 2 | 未着手 | FR-009 | 無 | 要望・日本 |

## 10. 絞り込み（FILT）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| FILT-01 | 見出しからの絞り込み（一意値のチェックボックス・件数付き） | 1 | 確認済み | FR-009 | 一部 | v1.3.0 は値の選択まで（§219）。v1.4.0 で件数を追加。ADR 0040・0041、GitHub #1073・#1103。gate-proofs 第341〜342節（全行の件数、検索・再選択・取消・上限、X11実操作）。STAT-02 の上位・割合・ヒストグラムは別項目 |
| FILT-02 | 条件の組み合わせ（AND / OR / NOT・含む・一致・範囲・空・正規表現） | 1 | 確認済み | FR-009 | 多 | GitHub Issue #826 で AND・含む・一致・上下限・空欄を表本体に反映。同じ列で複数の値を選べる（§219）。GitHub Issue #1128 で列をまたぐ OR 1組と個別の NOT を追加（gate-proofs §358）。正規表現と両端を含む範囲を #1154 で接続（gate-proofs §371）。括弧・否定の入れ子と見出し操作は #1210・#1212（row_query_where_survives_heading_sort_and_rejected_input、gate-proofs §399–400） |
| FILT-03 | 絞り込んだ行だけを保存 / 書き出し / 削除 | 1 | 確認済み | FR-009 | 一部 | 表示行の別ファイル出力は gate-proofs §343–344。表示中の抽出行を件数確認後に削除する `:delete-filtered` は §387–388（本文10万行まで）。元の形式で別ファイルに保存する `:save-visible` は §390–391（表示本文1〜10万行）。競合・Modern / CSVed。GitHub Issue #8（業務ペルソナ 5 人の洗い出し・`_work/reports/2026-11-05-nene-ledger-persona-needs.md`）でフェーズ 1 へ |
| FILT-04 | 条件の保存と再利用 | 2 | 未着手 | FR-009 | 少 | 競合・Easy |
| FILT-05 | ファセット（サイドバーに列ごとの値の分布・数の範囲・空欄） | 2 | 未着手 | FR-009 | 少 | 要望・OpenRefine / Datasette |
| FILT-06 | 重複している行・一意の行だけを見る | 2 | 未着手 | FR-009 | 一部 | 単一列の重複行は gate-proofs §346、1回だけ現れる値の行は #1148・§368。いずれも空欄・欠落を除外し、頻度の上限内。行全体の比較は未対応。要望 9 |
| FILT-07 | 式による絞り込み（列の値の比較・関数） | 3 | 未着手 | FR-009 | 一部 | 競合・Delimit / SmoothCSV |

## 11. 変換・整形（XFRM）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| XFRM-01 | 変換は列にかける規則として持ち、適用の前にプレビューと影響の件数 | 1 | 確認済み | FR-011 | 少 | ADR 0005・文献・Wrangler。#1262〜#1284 で :transform の件数・変換例、確認後に適用・取り消し・保存。transform_apply_needs_confirmation_then_undo_redo_and_save_keep_other_bytes・transform_case_and_spaces_save_only_explicit_changes、両OS実行（gate-proofs §425–436） |
| XFRM-02 | 大文字 / 小文字 / 先頭だけ大文字 | 1 | 確認済み | FR-011 | 多 | 競合。#1262〜#1284 で :transform の件数・変換例、確認後に適用・取り消し・保存。transform_apply_needs_confirmation_then_undo_redo_and_save_keep_other_bytes・transform_case_and_spaces_save_only_explicit_changes、両OS実行（gate-proofs §425–436） |
| XFRM-03 | 前後の空白・連続する空白・見えない文字の除去 | 1 | 確認済み | FR-011 | 一部 | 要望・CRM / 翻訳。#1284 で trim・compact を確認。#1286 で表の印に対応する文字を個別指定し除去。transform_remove_one_invisible_keeps_bom_header_joiner_and_other_spaces（gate-proofs §436–437） |
| XFRM-04 | 置換（文字列・正規表現）を列に | 1 | 確認済み | FR-011 | 多 | #1294 :transform 2 replace old,new と regex、transform_replace_blocks_overflow_and_saves_captures_once と X11 保存照合（gate-proofs §441） |
| XFRM-05 | 日付の形式の変換（曖昧さの解釈を選ぶ・読めない件数を先に） | 1 | 確認済み | FR-011 | 一部 | 文献・落とし穴 21。#1287 :transform 2 date dmy iso、transform_date_counts_unreadable_before_saving_and_preserves_clock と X11 の5万行照合（gate-proofs §438） |
| XFRM-06 | 数の形式（小数点・桁区切り・負の数 `(30.00)`・0 埋め・先頭の 0 の除去） | 2 | 未着手 | FR-011 | 一部 | 要望・経理 |
| XFRM-07 | 全角 ⇔ 半角・NFKC の正規化（明示の変換） | 1 | 未着手 | FR-011 | 無 | 文献・落とし穴 16・要望・日本。#1300・#1302 wide・narrow で英数記号、空白、カナを変換（gate-proofs §444〜445）。NFKC は未対応 |
| XFRM-08 | 和暦 ⇔ 西暦（明示の変換。元号の表はデータファイル・ADR 0008） | 2 | 未着手 | FR-011 | 無 | 要望・日本 |
| XFRM-09 | 重複の削除（キー列を選ぶ・最初 / 最後を残す） | 1 | 確認済み | FR-011 | 多 | 要望 9。#1296・#1298 :duplicates first・last と :delete-filtered、duplicates_keep_first_or_last_after_count_undo_and_save と X11 10万行の保存照合（gate-proofs §442〜443） |
| XFRM-10 | 空行・空列の削除 | 2 | 未着手 | FR-011 | 一部 | 競合 |
| XFRM-11 | 表記ゆれのクラスタリングと一括の統合（fingerprint・n-gram・距離） | 2 | 未着手 | FR-011 | 無（GUI のエディター） | 要望・OpenRefine |
| XFRM-12 | 転置（範囲・上限つきで全体） | 2 | 未着手 | FR-015 | 一部 | 要望・研究 |
| XFRM-13 | 縦持ち ⇔ 横持ち（melt / pivot・unpivot） | 2 | 未着手 | FR-015 | 一部 | 競合 |
| XFRM-14 | 列の値から列を作る（前の行との差・累計・構成比・連結・抜き出し） | 2 | 未着手 | FR-011 | 少 | 要望・Miller。GitHub Issue #8（業務ペルソナ 5 人の洗い出し・`_work/reports/2026-11-05-nene-ledger-persona-needs.md`）でフェーズ 2 へ（列の演算 XFRM-17 と対）。連結（`&`）と頭からの抜き出し（`LEFT`）は式で列を作る段でできる（ADR 0046）。前の行との差・累計・構成比は次の歩で、この行は `未着手` のまま |
| XFRM-15 | 正規表現で抜き出して新しい列に | 2 | 未着手 | FR-011 | 少 | 要望・VisiData |
| XFRM-16 | 列の並べ替えと選択をテンプレート（列の名前と順）に合わせる | 1 | 確認済み | FR-011 | 無 | 要望・EC / CRM。GitHub Issue #8（業務ペルソナ 5 人の洗い出し・`_work/reports/2026-11-05-nene-ledger-persona-needs.md`）でフェーズ 1 へ。#1312・#1314 column_template_export_uses_named_selection_in_filtered_order と X11 画面（§450〜451） |
| XFRM-17 | 列の演算（列 × 定数・列 ± 列・丸め方を選んで上書きか新しい列。税込・掛け率） | 2 | 実装済み | FR-011 | 一部 | GitHub Issue #8・ペルソナ EC / 経理（計算パレットの「列を作り直す」側。結果は値・ADR 0022）。パレットの「式で列を作る…」（ADR 0046・GitHub Issue #875・#877・gate-proofs 第 238・239 節）。v1.3.0 では新しい列を作り、式で作った列は書き直せる（§240）。元の任意列への上書きは対象外。v1.4.0 は事前案内と参照列の限定を追加（§349〜350）。四則・`&`・比較・`IF` `AND` `OR` `NOT`・`ROUND` `ROUNDDOWN` `ROUNDUP`・`NZ`・`LEFT`。10 万行まで。式の履歴（#879）。列名の途中で ↑ ↓ で候補を選び、Tab で入れる（#883・#899・gate-proofs 第249節）。見出しを押して列を入れる（#905・gate-proofs 第251節）。関数名も ↑ ↓ と Tab で補完する（#913・gate-proofs 第254節）。候補の残りを欄の中に薄く表示（#915・gate-proofs 第255節）。括弧の中は引数を案内する（#917・gate-proofs 第256節）。`[列]?` で税込・掛け率・2 列の連結のひな形を選ぶ（#929・gate-proofs 第261節）。式に名前を付ける（`税込 = …`）と、式を別のテキストのファイルに書き出す・読み込む（ADR 0046 の補足 3・GitHub Issue #888・#889・gate-proofs 第 243・244 節）。ファイルの順に列を追加し、後ろの式も参照先から評価。循環は行番号と列名で知らせる（#1051・第321節） |

## 12. 統計・要約（STAT）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| STAT-01 | 列の要約: 件数・空・一意の数・最小 / 最大・平均・中央値・分位点・長さ | 1 | 未着手 | FR-012 | 一部 | 件数・欠落・空欄・種類・重複・長さは gate-proofs §345–346。数として見る指定で最小・最大・平均・合計、読めない件数を表示（#1136、gate-proofs §362）。中央値と上下半分の中央値は数値1,048,576件まで（#1168、§378）。上限を超えた順位と頻度の一時退避が残る。要望 12。GitHub Issue #8（業務ペルソナ 5 人の洗い出し・`_work/reports/2026-11-05-nene-ledger-persona-needs.md`）でフェーズ 1 へ |
| STAT-02 | 値の頻度表（上位・件数・割合）とヒストグラム | 1 | 未着手 | FR-012 | 一部 | 上位5件と空欄・欠落を除く割合、値からの抽出まで（#1140、gate-proofs §364）。数値の等幅ヒストグラムは #1196・#1198（gate-proofs §392–393、数値1048576件まで）。上限超過時の退避が残る。要望・VisiData / Modern。GitHub Issue #8（業務ペルソナ 5 人の洗い出し・`_work/reports/2026-11-05-nene-ledger-persona-needs.md`）でフェーズ 1 へ |
| STAT-03 | ファイル全体のプロファイル（列ごとの読める率・空の率・異常の件数） | 2 | 未着手 | FR-012 | 少 | 文献・Wrangler の品質メーター |
| STAT-04 | ピボット・グループ集計 | 2 | 実装済み | FR-013 | 一部 | 競合。`:group by 列,…; sum …`（日付の列は `year`・`month`・`day` を添える） で 1〜8 列の組ごとに件数・合計・平均・除外の内訳を操作の一覧の箱に出し、Enter で組の明細（行の問いに組の絞り込みを渡す）、Esc で元の表示と箱の同じ組へ戻る。`名前.group.csv` を確認してから新しく作る（#1412・ADR 0055 の決定 2 と追記。試験: `group_key::tests`・`group_command::tests`・`viewer::tests::group_tests`（取引先＋月＋税区分・倉庫＋SKU＋ロット・実験条件＋測定日・全行と絞り込み・全部の組の明細の再集計・戻り・明細中の編集・取り消し・上限・既にある書き出す先・対象 0 行・CP932））。ピボット（列方向の展開）は無い。Windows の exe での確かめは gate-proofs 第519・520節 |
| STAT-05 | 集計行を下に固定表示 | 3 | 未着手 | FR-012 | 少 | 競合・SmoothCSV |
| STAT-06 | 時刻ごとの件数（時系列のヒストグラム） | 3 | 未着手 | FR-012 | 無 | 要望・ログ |
| STAT-07 | 簡単なグラフ | 3 | 未着手 | FR-012 | 少 | 競合・Ron's |
| STAT-08 | 概算（HyperLogLog・t-digest）を使うときは概算と明示 | 1 | 確認済み | FR-012 | 無 | ADR 0007。#1324〜1330 column_summary_estimate_is_labelled_and_cannot_filter、column_summary_quartiles_over_limit_mark_every_estimate、X11 110万行の画面（gate-proofs §456〜459） |
| STAT-09 | 集計パレット: 選んだ範囲か列に基本関数（SUM・AVERAGE・COUNT・COUNTA・COUNTBLANK・MIN・MAX・MEDIAN・一意の数・ROUND〈四捨五入／切り捨て／切り上げ〉）を当て、結果を値として見せる・貼る。数として読めなかった件数も出す。セルに式は保存しない（ADR 0022） | 1 | 確認済み | FR-012 | 一部 | 施主 2026-11-05・GitHub Issue #8。5 人とも SEC-01 と両立すると判断。VIEW-14 と同じ経路の別の入口。列合計の表示は VIEW-14（GitHub #1086）に実装。F1 :calc の7関数を #1254 で追加（§421）。合計・平均の丸め指定を #1256 で追加（§423）。中央値・空でない原文の種類数は #1260（§424、calculation_more_tracks_visible_and_all_rows_and_their_edits）。値の貼り付けは §421。`:check-split` の `sum` の節に、列ごとの計算の規則（丸めの桁・方法・時点、書いた率だけでの単位の換算、空欄・測定不能・数と読めない値・実測の 0 の区別、`blank zero`）を書ける（#1411・ADR 0055 の決定 1 と追記。試験: `sum_tally::tests`・`sum_column::tests`・`column_totals::tests`・`run_record::tests::a_ruled_total_writes_its_rule_and_the_counts_behind_it`・`viewer::tests::check_split_sums_by_the_written_rules_and_check_compare_replays_them`。Windows の実機では未確認） |

## 13. 結合・参照・ファイルの分割と連結（JOIN）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| JOIN-01 | 列の参照（VLOOKUP 相当） | 2 | 未着手 | FR-014 | 少 | 競合・Modern |
| JOIN-02 | 2 ファイルの結合（INNER / LEFT / RIGHT / OUTER・複数キー） | 2 | 未着手 | FR-014 | 少 | 競合・EmEditor |
| JOIN-03 | 別のファイルとの一致 / 不一致の抽出 | 2 | 実装済み | FR-014 | 少 | 競合・Delimit。#1403 §496。例外の抽出と一致件数 |
| JOIN-04 | 複数のファイルの縦の連結（列の名前で合わせる） | 2 | 未着手 | FR-014 | 一部 | 競合 |
| JOIN-05 | ファイルの分割（行数ごと・大きさごと・列の値ごと） | 2 | 未着手 | FR-014 | 一部 | 競合・EmEditor / Delimit |

## 14. 検証・規則（VALD）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| VALD-01 | 構造の検査（列数の不一致・不正な引用符・壊れた文字）を一覧し、該当の行へ飛ぶ | 1 | 実装済み | FR-023 | 少 | GitHub Issue #558・ADR 0038 の決定 1・2。既存の背景走査で4種類を数え、「問題の一覧…」から先頭へ、F8 / Shift+F8 で選んだ種類を巡る。同じ行の異なる種類は別件。見出し・前書きは列数検査だけ除外。未保存・外部変更時は件数を隠す。1 MiB を超える行も、完成した索引で全体を塊ごとに検査する（GitHub Issue #568・gate-proofs 第114節）。索引未完了の長い行は未検査と明示。表示・編集の上限は変えない。`structure_tests`・application の `structure_` テストと X11 自動操作（gate-proofs 第109節）。Windows画面でも4種類の件数・種類別の前後移動と原本不変を確認（GitHub Issue #597）。施主の手応えは未確認 |
| VALD-02 | 書式の規則（列の名前と順・必須・見方・長さ・**全角を 2 と数えるバイト数**・選択肢・正規表現・一意）を作って保存・共有 | 1 | 確認済み | FR-027 | 無 | 討議 D。GitHub Issue #8（業務ペルソナ 5 人の洗い出し・`_work/reports/2026-11-05-nene-ledger-persona-needs.md`）でフェーズ 1 へ 。#1076 で必須・半角数字の指定桁・前後空白の検査、違反行の抽出・理由・再検査まで（gate-proofs §354）。文字数・全角2の字幅と半角カナを #1161 で追加（§375）。違反セルの破線と編集時の再判定は #1164（§376）。正規表現を #1232、選択肢を #1234、数値と日付の見方を #1236 で追加（gate-proofs §410–412）。複数列の違反行を一括抽出し各セルを強調（#1238、§413）。規則の再編集とコピーは #1240（§414）。版付き規則の交換と保存は #1242・#1244（§415–416）。列番号と見出し名を name= で照合（#1306、§447）。保存時に見出しを name= で記録し、列の順が変わった表へ見出しで読み替えて再適用（#1428、§501）。一意は #1308・#1310、column_check_unique_reports_all_copies_before_filter_and_rechecks_changes と check_file_unique_is_per_column（§448〜449） |
| VALD-03 | 規則に違反したセルの強調・一覧・違反した行だけを取り出して直す | 1 | 確認済み | FR-027 | 無 | 要望 6。GitHub Issue #8（業務ペルソナ 5 人の洗い出し・`_work/reports/2026-11-05-nene-ledger-persona-needs.md`）でフェーズ 1 へ 。#1076 で必須・半角数字の指定桁・前後空白の検査、違反行の抽出・理由・再検査まで（gate-proofs §354）。文字数・全角2の字幅と半角カナを #1161 で追加（§375）。違反セルの破線と編集時の再判定は #1164（§376）。正規表現を #1232、選択肢を #1234、数値と日付の見方を #1236 で追加（gate-proofs §410–412）。複数列の違反行を一括抽出し各セルを強調（#1238、§413）。規則の保存と共有は §415–416。:faults の現在行一覧・移動、修正と Undo は #1248 column_check_faults_reveal_the_chosen_column_and_refresh_after_edits（§418）、抽出と再検査は §413。全行／絞り込み後の検査した行数を状態の行に表示（#1406、§502） |
| VALD-04 | 規則と方言を Frictionless Table Schema / CSVW の語彙で読み書き（ADR 0008） | 2 | 未着手 | FR-027 | 無 | 文献・Frictionless |
| VALD-05 | 取り込み先のプリセット（楽天・弥生・Shopify など）を規則ファイルとして同梱する。コードに焼き込まない。確かめた日付と出典を持つ（ADR 0008） | 1 | 確認済み | FR-027 | 無 | 討議 D（施主の判断）。GitHub Issue #8（業務ペルソナ 5 人の洗い出し・`_work/reports/2026-11-05-nene-ledger-persona-needs.md`）でフェーズ 1 へ。#1316・#1318・#1320・#1322 弥生通常仕訳と Shopify 顧客の部分検査を ZIP・MSIX に同梱、両包の原本一致検証（gate-proofs §452–455）。楽天は未収録 |
| VALD-06 | オープンデータの作成ルールの検査（1 セル 1 データ・機種依存文字・和暦だけの表記） | 3 | 未着手 | FR-027 | 無 | 要望・公開 |
| VALD-07 | 文字集合の規則（許される文字の範囲: JIS X 0201・半角カナ禁止・CP932 で表せる字だけ・絵文字禁止）で検査し、違反のセルへ飛ぶ | 1 | 確認済み | FR-027 | 無 | GitHub Issue #8・ペルソナ 人事（e-Gov・健保・自治体は許される文字が決まっている。桁数だけでは足りない）。#1161 で半角カナの禁止と該当行の抽出、理由表示、再検査（§375）。JIS X 0201 の図形文字と空白を #1230 で追加（gate-proofs §409）。違反箇所への移動は #1248、絵文字表示は #1250（§418–419）。CP932 は #1252 column_check_cp932_uses_the_saving_encoder_and_jumps_to_bad_text（§420）。符号化の可否を検査、往復の差は出力時に別途警告 |

## 15. 比較（DIFF）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| DIFF-01 | 2 つのファイルをキー列で突き合わせる差分（追加・削除・変更をセル単位） | 2 | 実装済み | FR-028 | 少 | #1402・ADR 0051・§495。分類集計まで。明細は #1403 |
| DIFF-02 | 差分だけを絞り込んで見る・差分を書き出す | 2 | 実装済み | FR-028 | 少 | 要望 7・#1403 §496 |
| DIFF-03 | 差分の取り込み（マージ） | 3 | 未着手 | FR-028 | 少 | 競合・SmoothCSV |
| DIFF-04 | 開いている内容とディスクの原本の差分 | 2 | 実装済み | FR-028 | 無 | 討議 B。#1400 保存前サマリーは §493–494。全差分の一覧は未対応 |

## 16. 保存・書き出し（SAVE）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| SAVE-01 | 一時ファイルに書いて置き換える保存（途中で落ちても元は残る） | 1 | 確認済み | FR-007 | 無（明記なし） | ADR 0005。保存の経路（store）と `--resave` の往復の実測は GitHub Issue #58（benchmarks 第 4 節）。画面から Ctrl+S（とパレットの「直したセルを保存する」）で、計画を作って裏の `SaveJob` で書いて置き換え、開き直すのは GitHub Issue #71（gate-proofs 第 58 節・X11 で直した 2 つのセルだけが変わり、引用と CRLF は元のまま）。進み具合と中止は SAVE-02、別名で保存は SAVE-11。未保存のまま閉じるときに尋ねる（保存して閉じる・保存しないで閉じる・やめる）のは GitHub Issue #73（gate-proofs 第 59 節）。施主の Windows の実機で、保存（`ReplaceFileW`）・Excel が開いているときに止まること・閉じるときに尋ねて保存することを確かめた（gate-proofs 第 60 節）  GitHub Issue #713：未知の幅広行の末尾と欠落セルを複製・保存・書き出しで保持。両OS61対象試験、Windows実窓10,002行の保存byte一致（gate171/bench46）。  GitHub Issue #719：行分割で追加した短行の末尾欠落を、後続の列操作後も保存/Exportで保持する。両OS各56固有対象とDocumentのUndo/Redoで確認（gate174）。。GitHub Issue #727で編集一覧の準備と削除済み/欠落差分の走査にも取消を接続（gate178/bench50、全保存の待ち上限は保証しない） |
| SAVE-02 | 保存を裏で・進み具合・中止・空きの事前の確認 | 1 | 未着手 | FR-007 | 無 | 討議 B・失敗のときに一時ファイルを消す経路（`discard`）は store にある。計画を作ることも裏で行い（GitHub Issue #130）、進み具合を状態の行に出して Esc でやめられる（GitHub Issue #132・store のテスト・1 GB で Esc・gate-proofs 第 73 節）。施主の Windows の実機で保存の Esc を確かめた（gate-proofs 第 86 節）。空きの事前の確認は GitHub Issue #515 で Windows に入れた：書き始める前に、保存先のフォルダのボリュームの空き（`GetDiskFreeSpaceExW`・今の利用者が使える分）と原本の大きさを比べ、足りなければ書き始めずに「保存先の空きが足りないので保存しませんでした（要る 1.2 GB・空き 300.0 MB）」と知らせる（原本は触らない・一時ファイルも作らない。store の `a_volume_without_room_is_refused_before_anything_is_written`・`saving_as_checks_the_room_when_the_source_tells_its_size`、adapters-windows の `the_free_space_of_a_folder_is_read`＝Windows の上で実際に読む・`make test-windows`）。見積もりは原本の大きさで、書き換えの増分は入れない。GitHub Issue #669（gate-proofs第149節・benchmarks第36節）：巨大編集値の正規化・引用・書込み途中にも取消を確認し、64MiB級3条件の取消待ちを計測。続くGitHub Issue #671（gate-proofs第150節・benchmarks第37節）で文字コード検査も背景へ移し、保存先の印/一回の許可/取消を維持した。同期cloneと一部全量コピーは残る。**X11（Unix）は std に空きを読む API が無いので確かめない**（書いている途中で尽きたら一時ファイルを消して止まる・原本は壊れない）。`rustix` を足すかは M2 の終わりに決める（ADR 0025 の施主の判断 6）ので、状態は変えない。空きが足りない実際のボリュームでの確かめはしていない。裏で回すことは ADR 0026 の決定 6 |
| SAVE-03 | 方言を変えて書き出す（文字コード・BOM・区切り・改行・引用の方針: 必要なときだけ / 全セル / 文字列だけ / なし） | 1 | 実装済み | FR-007 | 一部 | 要望 4・日本・パレットの「形式を変えて書き出す…」で、必ず別のファイルへ書く（ADR 0036・GitHub Issue #547・#549）。文字コードは UTF-8・UTF-8（BOM）・Shift_JIS・EUC-JP・UTF-16LE（BOM）、区切りはカンマ・タブ・セミコロン・縦棒、改行は CRLF・LF。引用の方針は「必要なときだけ」「全セル」の 2 つ（「文字列だけ」「なし」は入れていない・ADR 0036 の施主の判断 2）。読み戻しの往復は乱数の表のテスト、画面は Xvfb と Windows の exe の自動操作（gate-proofs 第 105 節）。施主の実機の確認はまだ  GitHub Issue #713：未知の幅広行の末尾と欠落セルを複製・保存・書き出しで保持。両OS61対象試験、Windows実窓10,002行の保存byte一致（gate171/bench46）。 |
| SAVE-04 | 保存の前の文字コードの検査（表せない文字・往復で変わる文字の一覧と置換の候補） | 1 | 実装済み | FR-023 | 無 | 討議 F・一部だけ：書き出しは、選んだ文字コードで表せない字のあるセルを書く前に全部数え、あれば書かずに件数を知らせて最初のセルへ移る（ADR 0036 の決定 5・GitHub Issue #547・#549）。保存（Ctrl+S）は書き換えた値だけを確かめる（GitHub Issue #393）。Shift_JISへの書き出しでは、往復で変わる字の件数を示して確認する（GitHub Issue #562）。通常保存・別名保存も現在表に残る編集セルの往復注意を件数で知らせ、既定取消・その保存1回限りの明示続行を求める（GitHub Issue #651・gate-proofs第140節。修正前の再現は第139節）。保存後の見出し・Undo基準は実際に書いた値へ揃える（GitHub Issue #657・gate-proofs第143節）。実際に表せない文字の案内はGitHub Issue #659で修正（gate-proofs第144節）。一覧はGitHub Issue #661で実装。現在の保存対象または直前の書出し対象を100件ずつ全件へ辿り、問題文字・位置・件数を表示して移動する。検査中止、原本更新、見出し・追加/移動した行列、保存許可の解除はgate-proofs第145節。置換候補はGitHub Issue #673で追加。既存の写像差6対または実際の読み戻しから、対象文字コードで安定して書ける1文字だけを提案し、根拠と限界を表示する。候補のコピーだけでは編集/保存せず、推測できない字は候補なし。gate-proofs第151節。EUC-JPの円記号・上線・マイナスの実読み戻し変化もGitHub Issue #675で同じ確認/一覧へ接続（gate-proofs第152節）。Shift_JIS集合は維持 |
| SAVE-05 | Excel 向けの書き出し（BOM・全セルの引用・数式の無害化を選べる）と「Excel で壊れる値」の警告 | 2 | 未着手 | FR-007 | 無 | 討議 E |
| SAVE-06 | 選んだ範囲・絞り込んだ行・選んだ列だけを書き出す | 1 | 確認済み | FR-007 | 一部 | 表示行は gate-proofs §343–344。単一矩形・連続列は #1170・#1172、gate-proofs §379–380。索引完成後、列全体は見出し付き、本文のみなら見出しなし。離れた範囲の同時指定は対象外。競合。GitHub Issue #8（業務ペルソナ 5 人の洗い出し・`_work/reports/2026-11-05-nene-ledger-persona-needs.md`）でフェーズ 1 へ |
| SAVE-07 | 他の形式への書き出し（JSON / JSON Lines / Markdown / HTML / SQL の INSERT） | 3 | 未着手 | FR-030 | 一部 | 競合 |
| SAVE-08 | xlsx の書き出し（全セルを文字列として保存し、相手の Excel で壊れない） | 2 | 未着手 | FR-030 | 無 | ADR 0008 |
| SAVE-09 | xlsx の読み込み（値と表示の書式のどちらを取るかを選ぶ） | 3 | 未着手 | FR-030 | 一部 | ADR 0008 |
| SAVE-10 | Parquet の読み書き（依存は導入の Issue で ADR） | 3 | 未着手 | FR-030 | 少 | ADR 0008 |
| SAVE-11 | 名前を付けて保存（別の名前・場所に、同じ方言で書く。元のファイルは変えない） | 1 | 確認済み | FR-007 | 多 | FR-007 の本文にあるのに行が無かった（GitHub Issue #85・一覧の漏れ）。書き方は保存の置き換え（ADR 0025）と同じ経路で、置き換え先だけが違う。GitHub Issue #111 で入れた：Ctrl+Shift+S・パレット。Windows は OS の画面（`GetSaveFileNameW`）、X11 はパレットの欄。まだ無いファイルは store の `save_absent` で作る（ADR 0028）。施主の Windows の実機で確かめた（gate-proofs 第 86 節） |

## 17. クリップボード・他のアプリ（CLIP）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| CLIP-01 | Excel とのコピー / 貼り付け（タブ区切り・HTML）。貼り付けでも型を推し量らない | 1 | 確認済み | FR-016 | 一部 | 要望・X11 のタブ区切りのコピーは Issue #30（gate-proofs 第 21 節）。貼り付けは GitHub Issue #115 で 1 つのセルと編集中の欄・パレットの欄まで（両方の OS・Excel の引用を解く `parse_tsv`・gate-proofs 第 70 節）。表への複数のセルの貼り付けは GitHub Issue #146（ADR 0029 の決定 1〜4・左上から束のまま・表の端を越えれば行と列を足す・1 つの値は範囲を埋める・1 手で戻す・100 万セルまで・gate-proofs 第 75 節・benchmarks 第 7 節）。HTMLはGitHub Issue #601・gate-proofs第141節。全セル文字列書式＋同じ値のTSV、両OSの形式取得とWindows Excel通常貼り付け12セルを自動照合。HTML生成も4 MiB上限。値属性でタブ・改行・前後空白を保持。文字列形式を明示した貼り付けでは受け手の型推測が残る。施主の Windows の実機で貼り付けを確かめた（gate-proofs 第 86 節）。X11 の大きな中身（`INCR`）は GitHub Issue #140 で受け取る（64 MiB まで・gate-proofs 第 74 節） GitHub Issue #689：Windows標準コピーで埋込NULを黙って短縮せず転送前拒否し、欄/clipboard保持を実機で確認（gate-proofs第159節）。 GitHub Issue #705：TSV生成中に既存4MiB上限で止め、部分結果を渡さない。両OS対象試験・Windows実窓の5MiB拒否/値保持を確認、生成部分の同一入力計測を記録（gate167/bench42）。 GitHub Issue #707：選択外セルを複製せず両形式へ借用投影し、両OS27試験と同一入力のDocument計測で確認（gate168/bench43）。 GitHub Issue #709：Cut原本収集も選択セルに限定、必要なUndo原本は保持（gate169/bench44）。 GitHub Issue #711：未観測の幅広行で追加列への貼付値を省略する不整合を修正し、対象外の原本複製も除去（gate170/bench45）。 |
| CLIP-02 | 見出し付きでコピー・形式を選んでコピー（CSV / Markdown / JSON / SQL） | 2 | 未着手 | FR-016 | 一部 | 競合・SmoothCSV |
| CLIP-03 | 外から貼った表の大きさが選択と違うときの扱い（はみ出し・行の追加）を確かめる | 1 | 確認済み | FR-016 | 少 | 扱いは ADR 0029 の決定 1〜4：貼る束は、選んだ最初の範囲の左上から束のまま書く（選択が束より小さくても大きくても束の大きさ・Excel のように繰り返して埋めない）。束が 1 つのセルで範囲が広ければ範囲の全部に書く。表の端を越えれば行と列を足し、1 手で戻る。上限（100 万セル・行と列の上限）を超えれば書かずに知らせる（application の `pasting_many_cells_writes_from_the_top_left_as_one_step`・`pasting_past_the_edges_adds_rows_and_columns`・`one_undo_takes_back_a_paste_with_its_added_rows_and_columns`・`pasting_one_value_over_a_range_fills_it`・`pastes_beyond_the_row_and_column_limits_are_refused_early`・`pastes_that_cannot_be_written_change_nothing`。`make test-windows` で Windows の上でも通る）。X11 は Xvfb で、最後の行に 2 行 × 3 列を貼って行と列が足されることを見た（gate-proofs 第 75 節）。施主の Windows の実機で貼り付けを確かめた（gate-proofs 第 86 節）。2026-11-16 に確認済みにした（GitHub Issue #509） |
| CLIP-04 | ドラッグ＆ドロップでファイルを開く | 1 | 確認済み | FR-016 | 多 | 窓に落としたファイルは、どれも新しい窓で開く（施主の判断 2026-11-08・自分の exe をその道筋を付けて起こす・ADR 0028 の決定 1 と同じ作り・GitHub Issue #243）。X11 は XDND の版 5（`XdndAware`・`XdndStatus` で写して受け取る・`XdndSelection` を `text/uri-list` で読む・`XdndFinished`）。`file:` の URI の読み方は ui-x11 のテスト（`file_uris_become_paths`）。Xvfb で XDND の送り手を真似る道具から 2 つ落として 2 つの窓が開いた（gate-proofs 第 93 節）。Windows は `DragAcceptFiles`・`WM_DROPFILES`。施主の Windows の実機で、エクスプローラーから 2 つ落として 2 つの新しい窓が開き、元の窓が残ることを確かめた（gate-proofs 第 94 節） |
| CLIP-05 | 「既定のアプリ」としての関連付け・コマンドラインから開く（行や列を指定して） | 2 | 未着手 | FR-016 | 一部 | 競合・SmoothCSV |

## 18. 自動化・繰り返し（AUTO）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| AUTO-01 | 操作の手順（レシピ）の記録・名前を付けて保存・別のファイルへ再生。形式は独自の版付きテキスト（ADR 0008） | 2 | 実装済み | FR-029 | 少 | 討議 C・文献・Wrangler / OpenRefine。GitHub #1407（ADR 0052）：`:recipe-save` が今の式の列・行の条件・列の並べ方・最後の照合と書き出しを `.nlrecipe` に新しく書き、`:recipe-load` が見出しの名前で今の表に読み替えて確かめ、二度目の Enter で当てる（app の `procedure_applied_to_reordered_columns_equals_the_manual_sequence`・`procedure_refusals_name_the_step_and_change_nothing`・`procedure_edit_after_check_and_cancel_midway_leave_the_table`・`procedure_failure_midway_restores_and_one_undo_removes_formulas`・`procedure_later_step_uses_a_formula_column`）。当てた手順は、`:check-split …; record` の実行の記録（`名前.run.csv`）に名前・形の版・読んだバイト列の SHA-256・当てた後の変更の有無として残り、式で作った列の式も残る（記録の版 3）。`:check-compare` は式か手順の違いを作り方の違いとして `前 → 今` で並べる（GitHub #1410・ADR 0054 の追記。app の `recipe_and_formulas_are_recorded_and_compare_as_the_same`・`recipe_record_follows_edits_undo_and_a_cancelled_application`、application の `recipe_and_formula_entries_are_unambiguous_for_awkward_names`・`a_different_formula_is_named_as_the_way_the_result_was_made`・`a_record_without_recipe_or_formulas_keeps_its_bytes`）。Windows の OS の選択画面と翌月の実ファイルでの実測はまだ |
| AUTO-02 | 手順を読める形で書き出す・編集する | 2 | 実装済み | FR-029 | 少 | 討議 C。GitHub #1407（ADR 0052）：手順は列を見出しの名前で書く UTF-8 のテキストで、手で直せる。識別行・版・知らない段階・列の番号を読むときに断る（application の `example_reads_and_writes_back_the_same_text`・`identity_version_unknown_steps_and_numbers_are_refused`） |
| AUTO-03 | コマンドパレット（全操作を名前で探して実行） | 2 | 実装済み | FR-029 | 一部 | 競合・Modern / SmoothCSV・呼び出しは Ctrl+Shift+P（施主 2026-10-26。Ctrl+P は印刷 PRNT-01 に空ける）・Issue #41（gate-proofs 第 30 節。検索は英語とローマ字・IME はまだ）。2026-11-09：漢字とかなで引く（#303）・最近使った操作（#309）・開いている間の別の段のキーで段を替える（#290）・試す段は箱を下へ（#311）・2 段目の注と印（#312）・見出しの行を 2-3 で絞る（#315） |
| AUTO-04 | キー割り当ての変更 | 2 | 未着手 | FR-029 | 一部 | 競合 |
| AUTO-05 | 手順をコマンドラインから流す（GUI なしの一括処理） | 3 | 未着手 | FR-029 | 少 | 競合・SmoothCSV / EmEditor |
| AUTO-06 | SQL での問い合わせ（SELECT・WHERE・GROUP BY・ORDER BY・JOIN。読み取り専用。GUI と同じ自前のエンジンへの入口・ADR 0008） | 3 | 未着手 | FR-029 | 少 | 討議 C（施主の判断） |
| AUTO-07 | スクリプト言語の組み込み（JavaScript / Python など） | — | やらない | FR-029 | 少 | 依存が大きい・ADR 0007 の趣旨 |
| AUTO-08 | OpenRefine の操作履歴（JSON）の取り込み | 3 | 未着手 | FR-029 | 無 | ADR 0008 |

## 19. 日本語・地域（JP）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| JP-01 | CP932 と JIS の Shift_JIS を区別して選ぶ。日本語の既定は CP932 | 1 | 確認済み | FR-002 | 少 | 文献・落とし穴 13・CP932 の判別と復号は Issue #17・#18、2 バイト目と重なる区切りは Issue #35（gate-proofs 第 26 節）。JIS の Shift_JIS との区別は、CP932 の拡張を見分ける規則を GitHub Issue #780 で core に置いた（JIS X 0208 の 6,879 字と一致・gate-proofs 第 198 節）。#1340〜1346、ADR 0049。jis_shift_exports_syntax_bytes_separately_from_cell_characters、全件照合と両 OS で再起動（gate-proofs §464〜467） |
| JP-02 | 波ダッシュなど、往復で変わる文字の警告 | 1 | 実装済み | FR-023 | 無 | ADR 0036 の決定 6・GitHub Issue #562。Shift_JIS 書き出し前に対象セル数を示し、明示して続けるまで書かない。検証は gate-proofs 第111節。通常保存・別名保存も現在表に残る編集セルを対象に、既定取消・その保存1回限りの明示続行を求める（GitHub Issue #651・gate-proofs第140節）。Windowsの画面でも対象2セルの警告・既定取消・明示続行・次回の再警告と出力バイトを確認（GitHub Issue #594）。施主の実機の手応えは未確認。EUC-JPの円記号・上線・マイナスの実読み戻し変化もGitHub Issue #675で同じ確認/一覧へ接続（gate-proofs第152節）。Shift_JIS集合は維持 |
| JP-03 | 機種依存文字・絵文字（Shift_JIS で表せない文字）の検出と置換の候補 | 1 | 確認済み | FR-023 | 無 | 要望・日本。Shift_JIS・EUC-JP への書き出しで、表せない字のあるセルの数と最初の所を知らせる（SAVE-04 の行）。GitHub Issue #661で問題文字・コードポイント・全件数のページ一覧と移動を追加（gate-proofs第145節）。置換候補はGitHub Issue #673で追加。既存の写像差6対または実際の読み戻しから、対象文字コードで安定して書ける1文字だけを提案し、根拠と限界を表示する。候補のコピーだけでは編集/保存せず、推測できない字は候補なし。gate-proofs第151節。JIS 指定の6対の候補・符号化できない絵文字等の候補なし・移動と原本不変を両OSの対象試験と画面で確認（#1372・gate-proofs §480）。自動置換はしない |
| JP-04 | 全角を 2 と数える桁数（バイト数）の表示 | 1 | 確認済み | FR-002 | 無 | 詳細ペインで文字数・ファイルのバイト数と区別し max-width と同じ桁数を表示。#1226、the_pane_counts_bytes_in_the_file_encoding、gate-proofs §407。 要望・経理（弥生）。GitHub Issue #8（業務ペルソナ 5 人の洗い出し・`_work/reports/2026-11-05-nene-ledger-persona-needs.md`）でフェーズ 1 へ |
| JP-05 | 全項目を `"` で囲んで保存 | 1 | 実装済み | FR-007 | 一部 | 要望・日本（Excel でできない）・「形式を変えて書き出す…」の引用符「すべてのセル」（ADR 0036・GitHub Issue #549）。Ctrl+S の保存は原本の引用のまま（変えない）。Xvfb と Windows の exe で、空のセルも `""` と書くことを見た（gate-proofs 第 105 節）。施主の実機の確認はまだ |
| JP-06 | 画面の表示言語（日本語・英語ほか）→ LANG-01〜04 に分けた | 1 | 取り下げ | FR-034 | 少 | 競合・SmoothCSV |
| JP-07 | 半角カナの検出と変換 | 2 | 未着手 | FR-002 | 無 | 要望・経理 |

## 20. 安全（SEC）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| SEC-01 | 数式を一切評価しない・外部のプログラムを起動しない | 1 | 確認済み | FR-031 | 多 | 文献・OWASP・数式を評価する処理も外部のプログラムを起動する処理も無い。数式に見えるセルが表とコピーで字のまま残ることは application のテスト `formula_like_cells_stay_as_text`。外部のプログラムを起こすのは、自分の exe を起こし直して新しい窓を開くアダプターの 2 ファイルだけで、ほかはどのクレートでも CNF-016 が拒む（GitHub Issue #249・gate-proofs 第 95 節） |
| SEC-02 | 数式に見えるセル（`=` `+` `-` `@` タブ CR・全角の `＝＋－＠`）の強調と件数・DDE の形の警告 | 2 | 未着手 | FR-031 | 無 | 文献・OWASP |
| SEC-03 | Excel 向けの書き出しで無害化を選べる（既定は変えない） | 2 | 未着手 | FR-031 | 無 | 討議 E |
| SEC-04 | 病的な入力（巨大なセル・引用の地獄・不正なバイト列）で落ちない・固まらない | 1 | 確認済み | FR-031 | 無 | 文献・セキュリティ・巨大なセルと閉じない引用符は Issue #13・#15・#23（gate-proofs 第 16 節）、読めないバイトは復号で知らせる（Issue #18）。任意のバイト列で開く道と全部を書き出す道が落ちないことは app のテスト `arbitrary_bytes_open_and_dump_without_failing`（ファズに近い 400 通り）。約 100 MB の引用符だけ・行ごとに閉じない引用符・組み違いの引用符・無作為のバイトは、どれも 0.5〜1.1 s で索引を作り終え、末尾へ 16〜24 ms、記憶 20〜34 MB（release・Xvfb・GitHub Issue #255・benchmarks 第 18 節）。本物のファザー（cargo-fuzz）は使っていない |
| SEC-05 | データを外に送らない（クラウド・AI・テレメトリ・Web からの取り込みなし） | 1 | 確認済み | FR-031 | 一部 | 討議 J・外へ送る処理は無い。外へ送る API（`std::net`・Windows の `WinHttp` など）と `Win32_Networking` の機能は、どのクレートでも CNF-016 が拒む（GitHub Issue #249・gate-proofs 第 95 節）。外部クレートは CNF-013 の許可表と cargo-deny が守る |

## 21. 操作性・アクセシビリティ（A11Y）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| A11Y-01 | キーボードだけで全操作（ショートカットの一覧つき） | 1 | 確認済み | FR-032 | 一部 | 討議 I・要望 11・キーでの移動・選択・コピー・拡大・配色・コマンドパレット（Issue #22・#28・#30・#34・#37・#41）。行全体・列全体の選択（Shift+Space・Ctrl+Space）と列を左右へ移すキー（Ctrl+Shift+PageUp / PageDown）は Issue #62（パレットにも・両方の OS のキーのテスト）。キーの一覧はパレットの「キーの一覧を見る…」（Issue #63・gate-proofs 第 47 節・一覧の各行の割り当てを両方の OS のキーのテストが確かめる）。施主の Windows の実機で行全体・列全体の選択・列を移すキー・キーの一覧を確かめた（gate-proofs 第 96 節） |
| A11Y-02 | フォーカスがいつも見える・高コントラストのテーマ | 1 | 確認済み | FR-032 | 無 | 討議 I・カーソルは色に加えて枠でも見せる（Issue #32・gate-proofs 第 23 節）。全配色でカーソルの枠と背景の 3.0 以上をテストで求め、高コントラストの組み込み配色もある（Issue #34・第 25 節）。OS の高コントラストが有効なら起動時にその明暗の高コントラストの配色で開き、保存した配色より優先する（GitHub Issue #275・core の `ThemeChoice::resolve` のテスト。X11 は GTK の `HighContrast` / `HighContrastInverse` を Xvfb で、Windows は施主の実機で確かめた・gate-proofs 第 98 節） |
| A11Y-03 | OS の文字の大きさ・拡大率に従う | 1 | 確認済み | FR-021 | 少 | 討議 I・Windows の拡大率に従う（Issue #58・gate-proofs 第 45 節）。OS の文字の大きさは起動時に読み、表と詳細ペインの文字の大きさ（利用者の段）に掛けていちばん近い段で描く（施主の判断 2026-11-08・Windows は「テキストを大きくする」の `TextScaleFactor`・X11 は `Xft.dpi`・GitHub Issue #263・application の `os_text_scale_picks_the_nearest_step`・Xvfb で `Xft.dpi: 144` のとき表が 150%）。X11 の窓の倍率（画面の dpi）は当面 100%。施主の Windows の実機で「テキストのサイズ」を大きくして表の字が大きくなることを確かめた（gate-proofs 第 96 節）。アプリの中の拡大は VIEW-12 |
| A11Y-04 | スクリーンリーダー（Windows の UI Automation の Grid） | 2 | 未着手 | FR-032 | 無 | 討議 I・ADR 0002 の残る穴 |
| A11Y-05 | 複数のファイルをタブで開く・ウィンドウを分ける | 2 | 未着手 | FR-032 | 一部 | #881 で2ペインと別窓を併用（ADR 0050・gate-proofs 第490節）。タブは未実装 |
| A11Y-06 | 最近のファイル・作業状態（列の幅・絞り込み）の復元 | 2 | 未着手 | FR-024 | 一部 | 競合 |
| A11Y-07 | スクリーンリーダー（Linux の AT-SPI） | 3 | 未着手 | FR-032 | 無 | 討議 I |

## 22. ファイル・監視（FILE）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| FILE-01 | 外部の変更の検出（原本が変わったら示し、保存を止めて選ばせる） | 1 | 実装済み | FR-019 | 一部 | ADR 0005。保存の前と置き換えの直前に、開く前に取った印（大きさ・更新日時・Unix の dev と inode）と比べて止める経路は GitHub Issue #60（store の `stamping`・テスト `a_file_changed_after_opening_is_not_overwritten`・`a_change_while_writing_stops_before_the_replacement`）。開いている間の通知と選択画面は後述の#551・#552で実装。窓の保存では、開く前に取った印を保存に渡し、計画を作る前にも比べる（GitHub Issue #71・gate-proofs 第 58 節）。**開いている間に示す**のは GitHub Issue #551（ADR 0039 の決定 1・2・4）：窓が前面に来たとき（X11 の `FocusIn`・Windows の `WM_ACTIVATE`）に印を比べ、変わっていれば状態の行で言い続け、読み直すまで表を動かさない。F5（パレットの「ファイルを読み直す」）で、同じ読み方のまま読み直す（カーソルの行と列は保つ）。書き換えがあれば、もう一度 F5 で捨てて読み直す。Xvfb と Windows の exe の自動操作（gate-proofs 第 106 節）。**保持した古い原本が読める場合だけ別名保存**を選べる（GitHub Issue #552・施主受理）。原本の印を開始前と置換直前に比べ、元の保存先を拒否。保持できない場合は編集の破棄と読み直し／取消だけで、Enterは取消。未確定入力も保護する。Linux・Windowsの対象テスト、X11画面操作はgate-proofs第124節。Windows画面の救出・取消・救出不能時の保護と、保存開始失敗から選択画面へ進むことは第126節（GitHub Issue #591・#592）。古い原本を失った場合の救出は別途。施主の実機の確認はまだ |
| FILE-02 | 外部の変更で再読み込み（未編集なら自動・選べる） | 2 | 未着手 | FR-019 | 一部 | 競合・Modern / SmoothCSV |
| FILE-03 | 追記の追従（tail） | 2 | 未着手 | FR-019 | 少 | 討議 K・要望・ログ |
| FILE-04 | ロックされたファイル（Excel が開いている）を読み取り専用で開く・保存先のロックで再試行 | 1 | 確認済み | FR-019 | 少 | ADR 0002・scan は Windows で、他のアプリの書き込みと削除を妨げない共有の指定で開く（Issue #11。型検査だけ）。開くときに原本を保存で置き換えられるかを store の `write_access::write_blocker` で見て（Windows は保存の前と同じ `lock_probe`・共有違反ならほかのアプリが開いている。Unix は書き込みの権限）、書けなければ読み取り専用（EDIT-13）で開き、状態の行で理由を知らせる（GitHub Issue #240・store のテスト `a_file_opened_without_sharing_is_locked_until_closed` は `make test-windows` で Windows で走る）。施主の Windows の実機で、Excel が開いているファイルを落とすと読み取り専用で開き理由が出ることを確かめた（gate-proofs 第 94 節）。保存先のロック（Excel が開いている）で書き始めず、閉じてからの Ctrl+S で保存できることは、施主の Windows の実機で確かめた（gate-proofs 第 60 節の 3）。置き換えの一時的なロックの自動の再試行（約 1.6 秒）と、解けないロックで原本と一時ファイルが残り、放せばもう一度で置き換わることは Windows の上の単体テスト（`file_replacing` の `a_file_held_without_sharing_stays_and_is_reported_locked`・gate-proofs 第 101 節）。保存できない知らせに「閉じてから Ctrl+S · 別名は Ctrl+Shift+S」（GitHub Issue #336・新しい文言は実機でまだ見ていない） |
| FILE-05 | ファイルの複製・名前の変更・ごみ箱へ | 3 | 未着手 | FR-018 | 少 | 競合・Modern |
| FILE-06 | ネットワーク共有の上のファイル（遅い・切れる）で固まらない | 2 | 未着手 | FR-019 | 無 | NeNeDocket の経験 |

## 23. 印刷（PRNT）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| PRNT-01 | 印刷・PDF（選んだ範囲・ページ数の上限・見出しの繰り返し。OS の印刷の仕組みに乗る・ADR 0008） | 3 | 未着手 | FR-017 | 少 | 討議・残った論点 6 |

## 24. 生成（GEN）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| GEN-01 | テストデータの生成（種を固定・空や重複を一定の割合で・日本語） | 3 | 未着手 | FR-033 | 無（GUI のエディター） | 要望・QA |
| GEN-02 | 境界値の行を足す（空・巨大・特殊文字・数式に見える値） | 3 | 未着手 | FR-033 | 無 | 要望・QA |

## 25. 窓（WIN）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| WIN-01 | 自前のタイトルバー（アプリ名・ファイル名・未保存と読み取り専用の印） | 1 | 確認済み | FR-025 | 無 | ADR 0013・X11 は Issue #27（アプリ名とファイル名まで。未保存と読み取り専用の印は編集を入れてから・Windows は Issue #55 で施主の実機で確かめた（gate-proofs 第 42 節））。未保存の印 `●` は GitHub Issue #69（保存すると消える・#71）。OS の窓の名前（タスクバー・Alt+Tab）にも同じ印と、名前を付けて保存した後の名前を出すのは GitHub Issue #167（X11 は gate-proofs 第 79 節・Windows の実機は gate-proofs 第 86 節）。読み取り専用の印（ファイル名の後ろに「（読み取り専用）」）は GitHub Issue #238（#239）で入れ、施主の Windows の実機で確かめた（gate-proofs 第 94 節） |
| WIN-02 | 最小化・最大化 / 元に戻す・閉じるのボタン（自前で描く） | 1 | 確認済み | FR-025 | 無 | ADR 0013・X11 は Issue #27・WSLg で施主確認（gate-proofs 第 17 節）。Windows は Issue #55 で施主の実機で確かめた（gate-proofs 第 42 節） |
| WIN-03 | タイトルバーのドラッグで移動・ダブルクリックで最大化 / 元に戻す | 1 | 確認済み | FR-025 | 無 | ADR 0013・X11 は Issue #27・WSLg で施主確認（gate-proofs 第 17 節）。Windows は Issue #55 で施主の実機で確かめた（gate-proofs 第 42 節） |
| WIN-04 | 枠と角のドラッグでリサイズ（見えない縁の当たり判定とカーソル） | 1 | 確認済み | FR-025 | 無 | ADR 0013・X11 は Issue #27・WSLg で施主確認（gate-proofs 第 17 節）。Windows は Issue #55 で施主の実機で確かめた（gate-proofs 第 42 節） |
| WIN-05 | Windows のスナップ（端へのドラッグ・Win+矢印・Windows 11 の Snap Layouts） | 1 | 確認済み | FR-025 | 無 | ADR 0013・Windows は Issue #55 で `HTCAPTION`・縁・`HTMAXBUTTON` を OS に渡す形にした（OS が行う）。施主の実機でスナップを確かめた（gate-proofs 第 42 節。Snap Layouts は最初は出ず、DWM の枠を中身へ広げるのをやめて出た・第 99・100 節・GitHub Issue #282） |
| WIN-06 | Windows の影と角丸（DWM） | 1 | 確認済み | FR-025 | 無 | ADR 0013・Windows は Issue #55 で DWM に影（`DwmExtendFrameIntoClientArea`）と角丸（`DWMWA_WINDOW_CORNER_PREFERENCE`）を頼む形にした。施主の Windows の実機で影と角丸を確かめた（gate-proofs 第 99 節）。#282 で `DwmExtendFrameIntoClientArea` をやめた後も、影と角丸は施主の実機で残った（第 100 節・影は Windows 11 が角丸の窓に付けるもの。Windows 10 は確かめていない） |
| WIN-07 | X11 の移動・リサイズ・最大化をウィンドウマネージャーに頼む（`_NET_WM_MOVERESIZE`・`_NET_WM_STATE`・装飾を外す `_MOTIF_WM_HINTS`） | 1 | 確認済み | FR-025 | 無 | ADR 0013・Issue #27・WSLg で施主確認（gate-proofs 第 17 節）。他のウィンドウマネージャーはまだ |
| WIN-08 | システムメニュー（Alt+Space・タイトルバーの右クリック）とキーボードでの最小化 / 最大化 / 閉じる | 1 | 確認済み | FR-025 | 無 | ADR 0013。#1334・1336・1338 Windows 実機の対象窓へのメッセージ、Xvfb と Metacity の窓メニューと操作（§461〜463）。X11 のメニューは対応 WM のみ。WSLg では拡張なし |
| WIN-09 | 倍率の変更（Per-Monitor v2）でタイトルバー・ボタン・縁の当たり判定が崩れない | 1 | 確認済み | FR-025 | 無 | ADR 0013・固定の画素は倍率の 1 つの経路（`GlyphMetrics::px`）で掛け、`WM_DPICHANGED` で測り直して置き直す（Issue #58）。125% と 150% の画面とその間の移動を施主の実機で確かめた（gate-proofs 第 45 節）。150% の配置はテスト |
| WIN-10 | 全画面（F11） | 2 | 確認済み | FR-025 | 一部 | ADR 0013・GitHub #1079・gate-proofs 第 339 節（Windows 2画面・X11 の通常と最大化、fullscreen_preserves_pending_edit_and_selection_from_key_and_palette）・GitHub #1394・gate-proofs 第 489 節（上端での一時表示・未保存の印） |
| WIN-11 | タイトルバーのボタンをスクリーンリーダーが読める（UI Automation） | 2 | 未着手 | FR-025 | 無 | ADR 0013・A11Y-04 |

## 26. 表示言語（LANG）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| LANG-01 | 6 言語の画面（日本語・English・简体中文・繁體中文・한국어・Español）。文言は core の 1 表 | 1 | 未着手 | FR-034 | 少 | ADR 0011・v1.3.0 で6言語に対応。列見出し・列要約・Vim モードは v1.4.0 で core に集約（gate-proofs §351〜352）。全画面の網羅は未確認。GitHub Issue #776 で core に土台（`Language`・`LanguageChoice`・`Word`・`wording` の 6 言語の表・最初の 10 語）を置いた（gate-proofs 第 196 節）。GitHub Issue #782 で表示言語を画面の状態に通し、閉じるときの確認を 6 言語にした（gate-proofs 第 199 節）。操作の名前 60 個は GitHub Issue #786 で移した（第 201 節・語は 75 個）。数を含む文の型紙（`wording::fill`）と状態の行の基本の文 30 語は GitHub Issue #789 で移した（第 202 節・語は 105 個）。知らせの文 145 語は GitHub Issue #793 で移した（第 203 節・語は 253 個）。表・詳細ペイン・セルの表示の文 99 語は GitHub Issue #794 で移した（第 204 節・語は 351 個）。パレットの文 176 語は GitHub Issue #795 で移した（第 205 節・語は 527 個）。検索は表示言語の名前で当たる（GitHub Issue #787・第 206 節）。app の失敗の文・Windows のファイルを選ぶ画面の題と種類の名前・無題の表の名前 46 語は GitHub Issue #810 で移した（第 210 節・語は 574 個）。5 言語の文言は専門家の人物設定で見直した（GitHub Issue #804・第 207 節。母語の人の確認はまだ）。日本語は 3 つの人物設定の監修で 115 文を直した（GitHub Issue #812・第 211 節） |
| LANG-02 | 既定は OS の言語に従う（起動時に観測・分からなければ English） | 1 | 確認済み | FR-034 | 少 | ADR 0011・OS の言語を読む口は GitHub Issue #778 で両方のアダプタに置いた（X11 は `LC_ALL` → `LC_MESSAGES` → `LANG`、Windows は `GetUserDefaultLocaleName`・gate-proofs 第 197 節）。v1.3.0 で起動時の解決に接続済み。gate-proofs §199・351（6言語と未知の言語での起動） |
| LANG-03 | 切り替えがその場で全部の語に効き、版付きの設定に残る | 1 | 未着手 | FR-034 | 少 | ADR 0011・設定の版 4 に希望（`language = system|<語>`）を残す形は GitHub Issue #778 で置いた（gate-proofs 第 197 節）。切り替える入口（パレットの「表示言語を選ぶ」・その場で試す・決めて残す）は GitHub Issue #784 で置いた（gate-proofs 第 200 節）。v1.3.0 で設定保存と即時切替に対応。v1.4.0 は計算済みの置換内訳も追従（#1144、§366）。全画面の網羅は未確認（ADR 0011、gate-proofs §351） |
| LANG-04 | 言語ごとの字形の選び直し（X11）・地域名の受け渡し（DirectWrite） | 1 | 確認済み | FR-034 | 無 | ADR 0011・基本字体は Noto Sans CJK JP（Issue #20）。GitHub Issue #665で、単純配置を確認した欠落字だけgeneric sans-serifで補完する（gate-proofs第148節）。v1.3.0 は固定。v1.4.0 は #1142 language_fonts_measure_content_and_chrome・language_formats_measure_each_probe、両 OS の実画面（gate-proofs §365） |

## 27. 配色テーマ（THEME）

| 番号 | 機能 | フェーズ | 状態 | FR | 競合 | 根拠 |
| --- | --- | --- | --- | --- | --- | --- |
| THEME-01 | nene-nib の組み込み 125 配色。画面の色はすべて 3 色から導く | 1 | 確認済み | FR-035 | 無 | ADR 0012・Issue #34（gate-proofs 第 25 節・全配色のコントラストのテスト）。Windows は Issue #59（gate-proofs 第 46 節） |
| THEME-02 | 既定は OS の明暗に従う（Windows の設定・X11 の GTK の慣習） | 1 | 確認済み | FR-035 | 一部 | ADR 0012・X11 は Issue #40（gate-proofs 第 29 節）。Windows は Issue #59（gate-proofs 第 46 節）（アプリ モードをダークにして開いた） |
| THEME-03 | 切り替え（名前を打つ・一覧で巡る）がその場で効き、版付きの設定に残る | 1 | 確認済み | FR-035 | 一部 | ADR 0012・起動の `--theme` と一覧で巡るキー（Ctrl+Shift+T）は Issue #34、設定に残すのは Issue #40、名前から選んでその場で試すのは Issue #41。Windows は Issue #59（gate-proofs 第 46 節） |
| THEME-04 | 全配色で字と背景・面・交互の行・選択のコントラスト 4.5 以上（テストで要求）。色だけで意味を伝えない | 1 | 確認済み | FR-035 | 無 | ADR 0012・A11Y-02・Issue #34（core の `theme_derivation` の全配色のテスト。交互の行はまだ無い） |
| THEME-05 | 利用者のテーマファイル（nene-nib の `.v1.theme`） | 3 | 未着手 | FR-035 | 少 | ADR 0012 |

## 28. やらないこと

| 機能 | 理由 |
| --- | --- |
| 型の自動の推し量りと自動の変換 | 製品の約束（FR-003）の否定 |
| 数式・セルの書式・複数のシート | 表計算ではない（SPECIFICATION 第 3 節） |
| データを外に送る機能（クラウド・共同編集・AI・テレメトリ・Web / API からの取り込み） | 経理や顧客のデータを扱う職場で使えなくなる（SEC-05・ADR 0008） |
| 外部の分析エンジン（DuckDB 等）の組み込み | ADR 0007 |
| スクリプト言語の組み込み（AUTO-07） | 依存が大きい。手順（AUTO-01）・SQL（AUTO-06）・コマンドライン（AUTO-05）で繰り返しの要望に応える（ADR 0008） |
| 地図のプレビュー | 範囲外。座標は文字列のまま保つ（KEEP-01） |
