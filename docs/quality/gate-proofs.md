# ゲート発火の証明 — NeNe Ledger

> 記録: 2026-10-22 / Issue #1（文書だけ・第 2 節）、Issue #2（機械の移植・第 3〜7 節）、Issue #9（中核の最初のクレート・第 8 節）、Issue #11 / #12（scan・第 9 節・2026-10-23）、Issue #16（カバレッジの作業領域・第 10 節）、Issue #18（最初の外部の依存・第 11 節）、Issue #19（application・第 12 節）、Issue #20（最初の窓・第 13 節）、Issue #21（裏の索引と状態の行・第 14 節）、Issue #22（キーでの移動・第 15 節）、Issue #23（閉じない引用符と判別・第 16 節）。公開後は GitHub の Issue #1（CI と ruleset・第 51 節）。以下は実行した結果のみ。
> 関連: QLT-007 / QLT-011 / QLT-013 / ADR 0001 / ADR 0010
> 🔴 2026-11-04 に公開リポジトリへ移った（ADR 0021）。本書の `Issue #N`（#1〜#68）は**公開前のローカル履歴の番号**で、GitHub の Issue とは別物。節の番号と記録はそのまま残す。

## 1. 環境と範囲

WSL2 の Ubuntu 24.04.5 LTS（x86_64）。Issue #1 の時点では Rust の道具が無かった（`cargo: command not found`）。
Issue #2（2026-10-22）: rustc 1.98.0（88d9e12ae 2026-08-18）/ clippy・rustfmt（同じツールチェーン）/ cargo-deny 0.20.2。rustup は apt の 1.26。
これらは実測時の版であり、今後使う版の正本は `rust-toolchain.toml`。Issue #2 の時点で製品コードは 0。workspace のメンバーは `xtask` だけ。

## 2. Issue #1 の文書整合（手で確かめたもの）

CNF-009（文書整合）は planned である。代わりに Issue #1 で、統合の前に Python の使い捨てのスクリプトで次を確かめた（スクリプトはリポジトリに置かない。検査器は Issue #2 で `xtask` に置く・ADR 0001 の決定 8）。

| 確かめたこと | 結果 |
| --- | --- |
| 4 つの規範文書の `### ID` の定義の数と、強制マトリクスの行の数 | 定義 66・行 66。漏れ・余り・重複なし |
| 定義ごとの「機械強制」の状態とマトリクスの状態の一致 | 不一致なし |
| active の行 | 0 件 |
| 全 `.md` の規則 ID（ARC / RS / QLT / CNF / GIT）の参照が定義に在るか | 未定義の参照なし |
| 全 `.md` の FR-NNN の参照が SPECIFICATION の表に在るか | 未定義の参照なし |
| 全 `.md` の相対リンク | 切れたリンクなし（本書を置いた後に再確認） |
| ADR の番号の参照 | 0001〜0007 は在る。0008 以降は NeNeDocket・nene-ruler・NeNe Nib の ADR を名指ししたものだけ |

🔴 これは手で 1 回確かめた記録。Issue #2 で CNF-009 を機械に置いた（第 5 節）。

## 3. `make prove` — 本物の道具に違反を食わせる（Issue #2）

`make prove` は `target/proofs/workspace` に `probe` だけの workspace を作り、根の `Cargo.toml` の lint の表をそのまま写して、違反を 1 つずつ書いては戻す。結果は `target/proofs/results.json`。実行 8.3 秒。

| # | 規則 | 命令 | 終了 | 実出力 |
| --- | --- | --- | --- | --- |
| P-01 | RS-019 | `cargo clippy --all-targets --quiet -- -D warnings` | 101 | `error[E0453]: expect(clippy::unwrap_used) incompatible with previous forbid` |
| P-02 | RS-019 | 同上 | 101 | `error: this lint expectation is unfulfilled` |
| P-03 | QLT-003 | 同上 | 101 | `error: #[allow] attribute found` |
| P-04 | RS-002 | 同上 | 101 | `error: wildcard matches only a single variant and will also match any future added variants` |
| P-05 | RS-002 | 同上 | 101 | `error[E0004]: non-exhaustive patterns: 'Mode::Mm' not covered` |
| P-06 | RS-007 | 同上 | 101 | `error: using a potentially dangerous silent 'as' conversion` |
| P-07 | RS-016 | 同上 | 101 | `error: use of a disallowed type 'std::collections::HashMap'` |
| P-08 | RS-018 | 同上 | 101 | `error: default numeric fallback might occur` |
| P-09 | RS-008 | 同上 | 101 | `error: missing documentation for a function` |
| P-10 | RS-012 | 同上 | 101 | `error: 'mod.rs' files are not allowed, found 'probe/src/probe10/mod.rs'` |
| P-11 | RS-011 | 同上 | 101 | `error: the function has a cognitive complexity of (13/10)` |
| P-12 | RS-011 | 同上 | 101 | `error: this function has too many lines (62/60)` |
| P-13 | RS-005 | 同上 | 101 | `error: used 'unwrap()' on 'Some' value` |
| P-14 | RS-005 | 同上 | 101 | `error: indexing may panic` |
| P-15 | RS-001 | 同上 | 101 | `error[E0603]: tuple struct constructor 'Id' is private` |
| P-16 | RS-003 | 同上 | 101 | `error[E0381]: used binding 'z' isn't initialized` |
| P-17 | RS-003 | 同上 | 101 | `error[E0063]: missing field 'b' in initializer of 'Config'` |
| P-18 | RS-010 | 同上 | 101 | `error: usage of an 'unsafe' block` |
| P-19 | RS-014 | 同上 | 101 | `error: use of 'println!'` |
| P-26 | RS-013 | 同上 | 101 | `error: use of a disallowed/placeholder name 'data'` |
| P-20 | QLT-004 | `cargo fmt --all --check` | 1 | `Diff in target/proofs/workspace/probe/src/main.rs:1:` |
| P-21 | RS-017 | `cargo run --release -p probe` | 101 | `attempt to add with overflow` |
| P-22 | QLT-011 | `cargo check --locked`（Cargo.lock を消した状態） | 101 | `error: cannot create the lock file ... because --locked was passed to prevent this` |
| P-23 | ARC-002 | `cargo check`（a ⇄ b の循環） | 101 | `error: cyclic package dependency: package 'a v0.0.0 (target/proofs/cycle/a)' depends on itself.` |
| P-24 | ARC-013 | `cargo deny --locked check licenses --deny license-not-encountered`（`allow = []`） | 4 | `rejected: license is not explicitly allowed` |
| P-25 | ARC-013 | 同上（`allow = ["MIT", "Apache-2.0"]`） | 4 | `error[license-not-encountered]: license was not encountered` |

`Gate proofs passed: 26 real-tool proofs`。P-24 / P-25 は自分のクレートのライセンス（`LicenseRef-NeNe-Ledger-1.0`・ADR 0009）で測った。

## 4. `cargo test -p xtask` — 自作の検査の正例と反例（Issue #2）

`make test`: **89 件すべて成功**（NeNeDocket の 80 件から、CNF-015 の差し替え・CNF-012 / CNF-013 の scan・GIT-004 の統合記録・GIT-005 の絶対パスのテストを足し引きした）。
`make lint`（clippy・全 target）・`make fmt-check`・`make doc-check`・`make deny`（`advisories ok, bans ok, licenses ok, sources ok`）・`make conformance`（`規約違反なし（検査 55 ファイル）`）も通った。

## 5. 実ファイルでの規約検査の発火（Issue #2）

実際のファイルに違反を 1 つずつ入れて `xtask conformance` を走らせ、すぐ元に戻した。戻した後は `規約違反なし`。

| 規則 | 入れた違反 | 実出力 |
| --- | --- | --- |
| CNF-009 | QUALITY_GATES のマトリクスで `QLT-006` を `active` に書き換えた | `QLT-006 の本文の状態とマトリクスの行が一致しない` と `QLT-006 は active だが証明行が無い` の 2 件 |
| CNF-010 | `Makefile` の末尾に Issue 番号の無いタスクの印 | `Makefile:116 — タスクの印には同じ行に Issue 番号（#N）が要る` |
| CNF-011 | `Cargo.toml` の `dbg_macro` を `"allow"` に | `Cargo.toml:77 — ゲートを無力化する設定である` |
| CNF-013 | `xtask/Cargo.toml` に `serde = "1"` | `xtask/Cargo.toml:17 — serde への依存は xtask/ に許されていない`（`cargo run --locked` では、その前に cargo が lock の更新を拒んだ。QLT-011 が先に効く） |

## 6. Git 規約の発火（Issue #2）

| 規則 | 入れた違反 | 実出力 |
| --- | --- | --- |
| GIT-003 | `.githooks/commit-msg` に件名 `update docs` | `GIT-003: subject must be ...`・終了 1。正しい件名 `build: 検査を移す (#2)` は終了 0 |
| GIT-004 | 統合記録が空のまま作業ブランチで `make validate-git` | 9 つの欄それぞれに `GIT-004: docs/issues/0002-port-machinery.md の統合記録の ... が空か、無い`（公開前の検証器。PR 本文を見る今の検証器の実測は第 51 節） |
| GIT-002 | 名前が形に合わない枝 `wip-branch` で `xtask validate-git` | `GIT-002: invalid branch name 'wip-branch'` |
| GIT-005 | 管理している `README.md` にホームディレクトリの絶対パスの行を足した | `GIT-005: README.md:32 に開発機に固有の絶対パスがある` |
| GIT-001 / GIT-003 / GIT-005 | `main` で `xtask validate-git`（全履歴 9 コミットと管理する全ファイル） | `Git conventions passed.`。存在しない Issue を引くコミットは単体テストでだけ見た（履歴に違反を作らないため） |

## 8. 中核の最初のクレート（Issue #9）

`crates/core`（`nene-ledger-core`・`#![no_std]`・依存 0）を置いた。`cargo test -p nene-ledger-core` 25 件成功（乱数で作った 5,000 の入力 × 6 方言で往復のバイト一致を含む・種は固定）。

| 規則 | 入れた違反（実ファイル） | 実出力 |
| --- | --- | --- |
| CNF-007 | `crates/core/src/lib.rs` の `#![no_std]` を消した | `nene-ledger-core は中核クレートだが、先頭の属性に #![no_std] が無い（ARC-003）` |
| CNF-012 / E0433 | `crates/core/src/byte_range.rs` の本番のコードに `std::time::SystemTime::now()` | xtask: `byte_range.rs:2 — std::time はアダプタ・scan・store の外で読まない`。`cargo check`: `error[E0433]: cannot find module or crate std in this scope` |
| CNF-013 | `crates/core/Cargo.toml` に `regex = "1"` | `regex への依存は crates/core/ に許されていない` |
| QLT-009 | `cargo llvm-cov -p nene-ledger-core --fail-under-regions 100`（実測 99.79% より上） | 終了 1 |

`make coverage`（下限 90%）: core の region **99.79%**（969 中 2 を逃す）・関数 100%・行 99.82%。

🔴 記録の手違い: 最初に CNF-012 を試したとき、違反の行をファイルの末尾（テストのモジュールの後ろ）に足したので発火しなかった。CNF-012 は本番のコード（桁 0 の `#[cfg(test)]` の次が `mod` の所より前）だけを見る仕様どおり。本番のコードに入れ直して発火を確かめた。

## 9. 読み取りの区画（Issue #11）

`crates/scan`（`nene-ledger-scan`・依存は core だけ・`unsafe` は 0）を置いた。`cargo test -p nene-ledger-scan` はユニット 13 件・結合 8 件が成功（結合は `CARGO_TARGET_TMPDIR` の一時ファイル）。違反を一時的に入れ、確かめた後に元へ戻した（差分の無いことを `diff -q` で確認）。

| 規則 | 入れた違反（実ファイル） | 実出力 |
| --- | --- | --- |
| CNF-014 | `crates/scan/Cargo.toml` の `mem_forget = "forbid"` を `"deny"` に | `crates/scan/Cargo.toml:1 — [lints.clippy] が workspace の表と違う。違ってよいのは unsafe_code = "deny" だけ` |
| CNF-015 | `crates/scan/src/source.rs` の本番のコードに `File::create(path)` | `source.rs:27 — File::create は書き込みの経路である。scan は原本を読むだけ（ADR 0005）` |
| CNF-015 | 同じファイルの `OpenOptions` に `.write(true)` | `source.rs:90 — .write(true は書き込みの経路である` |

🔴 見つかった穴（Issue #11）: 同じ場所に `std::fs::write(path, b"")` を書くと、CNF-015 は**発火しなかった**（`規約違反なし（検査 110 ファイル）`）。字句の表に無かったため。
Issue #12 で表に `std::fs` の書き込み・消去・名前の変更の関数を足した。同じ違反で `source.rs:27 — fs::write( は書き込みの経路である。scan は原本を読むだけ（ADR 0005）`（`make conformance` は失敗）を確かめた。

`unsafe` の 2 段（Issue #11 では未実施・Issue #12 で実施）。`crates/scan/src/source.rs` に、固定長の配列の 0 番目を `get_unchecked` で読む公開関数を一時的に置いた:

| 規則 | 入れた形 | 実出力 |
| --- | --- | --- |
| RS-010（`unsafe_code` の deny） | `// SAFETY:` はあるが `#[expect]` が無い | `error: usage of an unsafe block`（`-D unsafe-code`） |
| RS-010（`undocumented_unsafe_blocks`） | `#[expect(unsafe_code, reason = "RS-010: …")]` はあるが `// SAFETY:` が無い | `error: unsafe block missing a safety comment` |
| RS-010（正しい形） | `#[expect]` と `// SAFETY:` の両方 | 終了 0 |

参考: `cargo llvm-cov -p nene-ledger-scan` の region **96.44%**（scan は QLT-009 の下限の対象外。逃しているのは読み出しの失敗・`Interrupted`・型変換の失敗の経路）。

## 10. カバレッジの判定が履歴に依らないこと（Issue #16）

Issue #15 で `make coverage` が誤って落ちた。原因は、残った作業領域（`target/llvm-cov-target`）が集計に混ざったこと。同じ手順を直す前と後で回した:

| 手順 | 直す前 | 直した後（測る前に `cargo llvm-cov clean --workspace`） |
| --- | --- | --- |
| `cargo llvm-cov clean --workspace` → 6ac44e6（Issue #13）で `cargo llvm-cov -p nene-ledger-scan` → 今の版に戻して `make coverage` | region 2,106 中 243 を逃す・**88.46%**・終了 2 | region 1,867 中 4 を逃す・**99.79%**・終了 0 |

直す前でも、scan を測った後にコミットを跨がず core の 1 関数を書き換えただけでは再現しなかった（99.79%）。混ざる条件は特定していない。直し方は条件に依らない（毎回消す）。

## 11. 最初の外部の依存（Issue #18）

scan に `encoding_rs` 0.8.42 を足すとき、許可を書く前と後で回した（実ファイル・本物の依存）:

| 規則 | 許可を書く前 | 書いた後 |
| --- | --- | --- |
| ARC-013（cargo-deny） | `deny.toml` の `allow` が自前のライセンスだけ → `make deny`: `licenses FAILED`・終了 4 | `cargo deny list` の実測（Apache-2.0・BSD-3-Clause・MIT）を足す → `licenses ok` |
| CNF-013 | `crates/scan/Cargo.toml` に `encoding_rs` → `crates/scan/Cargo.toml:14 — encoding_rs への依存は crates/scan/ に許されていない`・終了 1 | xtask の許可表に足す → `規約違反なし` |

`cargo tree -p nene-ledger-scan -e normal`: `encoding_rs` が `cfg-if`・`core_detect`・`multiversion_no_op`（手続きマクロ）・`scopeguard`・`simdutf8` を連れてくる。0.8.35 なら `cfg-if` だけだが、0.8.40 の正しさの直し（2 バイトの文字コードの逐次の復号の境目・panic のときの初期化されていない記憶）を取るため 0.8.42 にした（CODING_RULES 第 5 節）。

## 12. application の最初の実ファイル（Issue #19）

`crates/application`（`#![no_std]`・依存は core だけ）を置いた。違反を一時的に入れ、確かめた後に元へ戻した（`diff -q`）:

| 規則 | 入れた違反 | 実出力 |
| --- | --- | --- |
| CNF-007 | `crates/application/src/lib.rs` の `#![no_std]` を消した | `nene-ledger-application は中核クレートだが、先頭の属性に #![no_std] が無い（ARC-003）` |
| CNF-012 | `table_view.rs` の本番のコードに `use std::time::Instant;` | `table_view.rs:4 — std::time はアダプタ・scan・store の外で読まない（ARC-007）` |
| CNF-013 | `crates/application/Cargo.toml` に `nene-ledger-scan` | `make conformance` は `--locked` でロックファイルの更新を拒んで終了 101（xtask に届く前に止まる）。xtask を `--offline` で直接走らせると `Cargo.toml:16 — nene-ledger-scan への依存は crates/application/ に許されていない` |

`make coverage` に application を足した（QLT-009）。core と application をあわせて region **99.24%**。

## 13. 最初の窓（Issue #20）— 仮想の X サーバでの確認（QLT-013）

`make screenshot`（Xvfb の 1024 × 640 × 24 に `crates/app/fixtures/screenshot.csv` を開いて `import` で撮る）の画像を目で見た（2026-10-23）。

- 1 回目: 表は出たが、(1) 改行の印 `↵`（U+21B5）が Noto Sans CJK JP に無く、字の無い印になった (2) 行の帯を窓の幅いっぱいに罫線の色で塗ったので、表の右に灰色の縦の帯が出た。印を `¶` に替え、帯を表の幅までにした（どちらも単体テストを足した）
- 2 回目: BOM の後ろから切れて見出しの引用符が外れる・日本語が描ける・先頭の 0（00123）と 1.20E+03 がそのまま・引用の中の区切り（Smith, John）と `""`・改行は `¶`・タブは `→`・欠けたセル（6 行目）は灰色で空のセルと区別・長い備考は列の右端で切り取られ、右は白。崩れは見つからなかった
- 🔴 この開発機（WSLg）では `/tmp/.X11-unix` が読み取り専用で、Xvfb が Unix の接続口を作れずに起動しなかった（`_XSERVTransSocketCreateListener: failed to bind listener`）。`make screenshot` は Xvfb を TCP（`-nolisten unix -listen tcp`）で待たせ、`DISPLAY=localhost:99` でつなぐ形にした
- 🔴 これは仮想の X サーバでの確認で、実機（WSLg・Xorg）のウィンドウマネージャーの下での移動・大きさの変更・題名は見ていない。Windows の窓は無い

ui-x11 の実ファイルで、違反を一時的に入れて戻した（`diff -q`）:

| 規則 | 入れた違反 | 実出力 |
| --- | --- | --- |
| CNF-002 | `frame_surface.rs` に `use cairo::XlibSurface;` | `frame_surface.rs:4 — XlibSurface を書いている。描画は ImageSurface に完成させてから転送する。X の surface は unsafe を要する（ADR 0002）` |
| CNF-012 | `running.rs` に `use std::env::var;` | `running.rs:7 — std::env はアダプタ・scan・store の外で読まない（ARC-007）` |

依存の許可（ARC-013）: `x11rb` と `cairo-rs` を足した直後の `make deny` は `licenses FAILED`（`target-lexicon` の `Apache-2.0 WITH LLVM-exception`）。実測どおり `deny.toml` に足して `licenses ok`。版の重複は無い（`cargo tree -d`）。

## 14. 裏の索引と状態の行（Issue #21）— 仮想の X サーバでの確認（QLT-013）

`make screenshot` の画像を目で見た（2026-10-23・debug の組み立て）:

| 開いたファイル | 撮った時点の状態の行 | 確かめたこと |
| --- | --- | --- |
| `crates/app/fixtures/screenshot.csv` | `7 行` | 索引が終わり、作業のスレッドの合図で窓が起き、結果を取り込んで描き直した |
| 約 300 MB・2 行目から閉じない引用符（`target/` に作って撮った後に消した） | `索引を作っています 33%` | 作っている途中の進み具合。🔴 閉じない引用符が判別の標本（64 KiB）の中にあるので、判別は引用を使わない方言を選び、引用符は文字として読まれた（下の「見つけたこと」） |
| 約 300 MB・閉じない引用符を 175,026 バイト目（標本の外）に置いた | `索引を作っています 42% · 175,026 バイト目の引用符が閉じていないかもしれません` | ADR 0018 の決定 1 の途中の知らせ。位置は手で数えて一致（見出し 17 ＋ 35 バイト × 5,000 ＋ 9） |

見つけたこと: 方言の判別（Issue #10）は、閉じない引用符の残る候補を 0 点にする。閉じない引用符が標本の中にあると、ADR 0018 の流れ（厳格に読み、見つけたら尋ねる）に乗らず、引用を使わない方言が選ばれる。ほかの行の正しい引用（`"Smith, John"`）も文字として読まれうる。扱いは別の Issue で決める。

## 15. キーでの縦の移動（Issue #22）— 仮想の X サーバでの操作（QLT-013）

`target/` に作った 5,000 行（＋ 見出し 1 行）のファイルを開き、索引を作り終えた後に xdotool でキーを送って撮った（2026-10-23）:

| 送ったキー | 画面 |
| --- | --- |
| PageDown | 先頭の行が 1 → 20（1 画面に全部入る 19 行ぶん） |
| End | 4,983〜5,001 行。最後の行が全部入る所で止まり、下は空き。状態の行は `5,001 行` |
| Home → ↓ × 3 | 先頭の行が 4 |

作り替え（CNF-003 で `Reader` を別のファイルへ）の後に End をもう一度送り、5,001 行目まで動くことを確かめた。

- 窓は `xwininfo -root -children` で探した。`xdotool search --name` はこの窓を見つけなかった（題名は `_NET_WM_NAME` だけに付けている）
- 窓の管理者が居ないので、xdotool は `XGetInputFocus returned the focused window of 1` と警告するが、`--window` で送ったキーは届いた
- 🔴 列の幅を見えている行の中身から決めるので、動くと列の幅が変わる（末尾は数字が長いぶん広い）。幅を固定するのは VIEW-02

## 16. 閉じない引用符が判別の標本にあるとき（Issue #23）— 仮想の X サーバでの確認（QLT-013）

`target/` に作った約 300 MB のファイル（見出し・`1,"Smith, John",正しい引用`・`2,山田,"閉じない引用符`・普通の行の繰り返し）を開いて撮った（2026-10-23・debug の組み立て。撮った後にファイルは消した）:

| 時点 | 画面 |
| --- | --- |
| 開いて 2 秒 | 最初の画面が出ている（範囲の取り出しが閉じない引用符のレコードの終わりを探しに行かない）。判別は `"` の引用を選び、`Smith, John` は 1 つのセル。3 行目は厳格に読まれ、閉じない引用符から先が 1 つのセル（`閉じない引用符¶3,鈴木,ふつうの行¶…`・1 MiB で切り詰め）。下の行は `索引を作っています 34% · 58 バイト目の引用符が閉じていないかもしれません` |
| 索引の後 | `3 行 · 58 バイト目の引用符が最後まで閉じていません` |

位置 58 は手で数えて一致（見出し 17 ＋ 1 行目 32 ＋ `2,山田,` の 9）。Issue #21 の同じ形のファイル（gate-proofs 第 14 節）では、判別が引用を使わない方言を選び、引用符は文字として読まれていた。

## 17. 自前のタイトルバーと縁（Issue #27）— WSLg の上での施主の目視（QLT-013）

WSLg のウィンドウマネージャーの `_NET_SUPPORTED` は `_NET_WM_MOVERESIZE`・`_NET_WM_STATE`・`_NET_WM_STATE_MAXIMIZED_VERT` / `_HORZ`・`_NET_FRAME_EXTENTS` などを含む（`xprop -root`・2026-10-26）。
Pollock の `results/source.csv` を開き、施主が WSLg の上で見て触った（2026-10-26）:

| 確かめたこと | 結果 |
| --- | --- |
| OS の枠と題名の帯が消え、自前のタイトルバー（題名・最小化・最大化・閉じる）だけになる | 良し |
| タイトルバーのドラッグで移動・ダブルクリックで最大化と元に戻す | 良し |
| ボタンに指を乗せた色（閉じるは赤）・最小化・最大化・閉じる | 良し |
| 縁と角でカーソルが変わり、ドラッグでリサイズ | 良し |

- 窓の `_MOTIF_WM_HINTS` は `0x2, 0x0, 0x0, 0x0, 0x0`（`xprop -id`）。ウィンドウマネージャーは影の分の外枠の窓（四方 32 画素）を残し、`_NET_FRAME_EXTENTS` は `38, 38, 59, 38` と飾りのある値のまま
- xdotool の `mousemove --window … click` は WSLg では窓に届かなかった（ポインターがルートの上と扱われる）。操作の確認は施主の手による
- 当たり判定と描画命令は core と application の純関数のテストで固定した（`window_chrome`・`document`）。ボタンの押し・離し・ドラッグの閾値・ダブルクリックは ui-x11 の `pointer` のテスト

## 18. 見出しの行の固定と列の幅の固定（Issue #26）— 仮想の X サーバでの操作（QLT-013）

`target/` に作った 5,000 行（＋ 見出し `id,name,city,amount`）のファイルを開き、索引を作り終えた後に xdotool でキーを送って撮った（2026-10-26。撮った後にファイルは消した）:

| 送ったキー | 画面 |
| --- | --- |
| （開いた直後） | タイトルバーの下に見出しの行（行番号 1）、その下に本体の行番号 2〜 |
| PageDown | 見出しの行は上に残り、本体の先頭は行番号 19（1 画面に全部入る本体の 17 行ぶん）。列の幅は開いたときと同じ |
| End | 見出しの行は上に残り、本体は 4,985〜5,001 行で止まる。列の幅は同じ（行番号の列だけがレコードの数の 4 桁に広がる） |

- 🔴 列の幅は先頭の 200 行で決めるので、`id` の列は 3 字のまま。4 桁の値はセルいっぱいに切り取られて見える

## 19. セルのカーソルと選択・横の移動（Issue #28）— 仮想の X サーバでの操作（QLT-013）

`target/` に作った 300 行 × 20 列（見出し `column_01`〜`column_20`）のファイルを開き、xdotool でキーを送って撮った（2026-10-26。撮った後にファイルは消した）:

| 送ったキー | 画面 |
| --- | --- |
| ↓ ↓ → → | カーソルの枠が本体の 3 番目の行（行番号 4）の 3 列目 |
| Shift+↓ ↓ → | 行番号 4〜6 × 3〜4 列目の矩形が選択の色、カーソルの枠は行番号 6 の 4 列目 |
| End | 表示の最初の列が 13 列目になり、20 列目の行番号 6 のセルにカーソルの枠（選択は畳む）。行番号の列は左に残り、見出しは列と一緒に動く |

- WSLg の上で施主がキー・Shift・クリック・横のホイールを触り、見出しの固定（Issue #26）と状態の行（Issue #29）とあわせて良しとした（2026-10-26）
- 🔴 最初に撮った画像は、組み立て直す前の古い実行ファイルのものだった（End で末尾の行へ飛んだ）。`cargo build -p nene-ledger` の後に撮り直した

## 20. 状態の行の読み方とカーソル（Issue #29）— 仮想の X サーバでの確認（QLT-013）

Pollock の `results/source.csv`（84 レコード・9 列）を開き、xdotool で ↓ ↓ → を送って撮った（2026-10-26）。状態の行は `84 行 · UTF-8 · カンマ区切り · LF · 9 列 · 4 行目 · 2 列目`。カーソルの枠は行番号 4 の 2 列目（`00:30`）にあり、状態の行の位置と一致した。

## 21. 選択のコピー（Issue #30）— 仮想の X サーバでの読み出し（QLT-013）

`target/` に作った 4 行のファイル（見出し `id,name,note`・改行を含むセル・`007`・タブを含むセル）を開き、xdotool で Shift+↓ ↓ Shift+End Ctrl+C を送った後、別のクライアント（使い捨ての python-xlib のスクリプト・作業フォルダの仮想環境）から `CLIPBOARD` を読んだ（2026-10-26。読んだ後にファイルとスクリプトは消した）:

| 求めた形 | 返った中身 |
| --- | --- |
| `TARGETS` | `TARGETS`・`UTF8_STRING`・`text/plain;charset=utf-8` |
| `UTF8_STRING` | `1\tAlice\t"line1\nline2"\r\n2\tBob\t007\r\n3\tCarol\t"tab\there"\r\n` |

見出しは入らず、`007` は変わらず、改行とタブを含むセルは `"` で囲まれた。状態の行は `… · 3 行 × 3 列をコピーしました`。

- WSLg の上で施主が Pollock の `results/source.csv` の範囲を選んで Ctrl+C を押し、Windows のアプリに貼って良しとした（2026-10-26。WSLg がクリップボードを Windows と共有する）

## 22. 詳細ペイン（Issue #31）— 仮想の X サーバでの確認（QLT-013）

`target/` に作った 40 行のファイル（長い英文・改行を含む和文のセル）を開き、xdotool で End と ↓ を送って撮った（2026-10-26。撮った後にファイルは消した）:

| 時点 | ペイン |
| --- | --- |
| End（セルの無い 4 列目） | 見出しの行に `4 列目`・`2 行目`・右端に `Ctrl+Shift+U で閉じる`。本文は `〈この行にはこの列のセルが無い〉` |
| ↓（311 字の英文） | 見出しの行に `3 行目　311 文字　UTF-8 で 311 バイト`。本文は 4 行に折り返し、左に青い帯 |

- WSLg の上で施主が Pollock の `results/source.csv` でペインと Ctrl+Shift+U の開閉を見て良しとした（2026-10-26）
- 確認用のファイルは、`Smith, John` を引用符で囲み忘れていたので、その行は列が 1 つ多い。`--dump` で読み方は正しいと確かめた（改行を含む引用のセルは 1 つ）

## 23. 選択の見えやすさと面の区切り（Issue #32）— 仮想の X サーバでの確認（QLT-013）

Pollock の `results/source.csv` を開き、xdotool で ↓ ↓ → Shift+↓ ↓ Shift+→ → を送って撮った（2026-10-26）。行番号 4〜6 × TIME・Qty・PRODUCTID の矩形の外周に青い枠、行番号 4〜6 と見出しの TIME・Qty・PRODUCTID が選択の色、カーソルの枠は行番号 6 の PRODUCTID。タイトルバーの下と状態の行の上に区切りの線。詳細ペインの見出しは `PRODUCTID　6 行目　4 列目　7 文字　UTF-8 で 7 バイト`（直す前は名前の最後の字が欠けて `PRODUCTII` に見えた）。

- WSLg の上で施主が見て良しとした（2026-10-26）。あわせて「選んだセルと同じ行と列に薄い背景色」の要望があり、Issue #33 にした

## 24. 選んだ範囲の行と列の帯（Issue #33）— 仮想の X サーバでの確認（QLT-013）

Pollock の `results/source.csv` を開き、xdotool で ↓ ↓ ↓ → → → を送って撮った（2026-10-26）。カーソルは行番号 5 の PRODUCTID。行番号 5 の行の他のセルと、PRODUCTID の列の他のセルが薄い帯（#F0F6FF）。行番号 5 と見出しの PRODUCTID は選択の色（Issue #32）。

- WSLg の上で施主が見て良しとした（2026-10-26）

## 25. 組み込みの配色（Issue #34）— 仮想の X サーバでの確認（QLT-013）

Pollock の `results/source.csv` を `--theme` で 4 つの配色（ライトの `neutral-light`・`gruvbox-light`、ダークの `ubuntu-aubergine`・`solarized-dark`）で開き、xdotool で ↓ ↓ → Shift+↓ Shift+→ を送って撮った（2026-10-26）。どの配色でも、表・見出しの行・行番号・選択の矩形と外周の枠・カーソルの枠・帯・詳細ペイン（帯は強調の色）・状態の行・タイトルバーが配色の役割から描かれ、字が読めた。ライトで強調が黄色の `gruvbox-light` は選択が淡い（百分率は仮）。

- WSLg の上で施主が Ctrl+Shift+T で配色を巡り、「どれもすごくいい」とした（2026-10-26）。既定は `neutral-light` のまま

## 26. Shift_JIS の 2 バイト目と重なる区切り（Issue #35）— 仮想の X サーバでの確認（QLT-013）

Issue #18 で断っていた `crates/app/fixtures/shift-jis-pipe.csv`（Shift_JIS・`|` 区切り・「表」は `95 5C`・「ソ」は `83 5C`）を開いて撮った（2026-10-26）。表は 4 行 × 3 列で、`表計算ソフト`・`能力表`・`ソース` がそれぞれ 1 つのセル。状態の行は `4 行 · Shift_JIS（CP932） · 縦棒区切り · LF · 3 列`。`--dump` でも同じ 4 行を UTF-8 の RFC 4180 で書き出した。

## 27. UTF-16 のファイル（Issue #36）— 仮想の X サーバでの確認（QLT-013）

`crates/app/fixtures/utf16le-tab.txt`（BOM 付きの UTF-16LE・タブ区切り・CRLF・値の中のタブ・空のセル・サロゲートの組の `𠮷`・`0012`・`1.20E+03`）を開いて撮った（2026-10-26）。表は 4 行 × 4 列で、値はそのまま（`0012`・`Smith, John`・`1.20E+03`）、値の中のタブは `→` で見え、空のセルは詳細ペインで `〈空のセル〉`。状態の行は `4 行 · UTF-16LE（BOM） · タブ区切り · CRLF · 4 列`。`𠮷` はこの字の大きさでは `吉` と見分けにくいが、`--dump` の書き出しで `𠮷` が正しいことを確かめた。

- WSLg の上で施主が見て良しとした（2026-10-26）

## 28. 文字の大きさの変更（Issue #37）— 仮想の X サーバでの確認（QLT-013）

Pollock の `results/source.csv` を開き、xdotool で ↓ と Ctrl+`=` を 4 回送って撮り（175%）、Ctrl+`0` と Ctrl+`-` を 2 回送って撮った（80%）（2026-10-26）。どちらも、表（見出しの行と行番号を含む）と詳細ペインの字だけが大きさを変え、タイトルバーと状態の行は同じ大きさ。状態の行の後ろに `文字の大きさ 175%` / `文字の大きさ 80%`。175% では詳細ペインも高くなり、表は 4 行ほど見える。

- Issue #38（施主が選んだ案）の後、175% で URL の列のセルを撮り直した。詳細ペインの高さは 100% のときと同じくらいで本文は 2 行ぶん、表は 7 行ほど見える
- Issue #39（施主の指摘）の後、300% で ProductDescription の列のセルを撮った。本文は 2 行で、値の 1 行目と `〈あと 5 行〉`。見出しの行の補助の情報は入りきらず見えない
- WSLg の上で施主が拡大と詳細ペインを触って良しとした（2026-10-26・Issue #37〜#39）

## 29. 設定を残すことと OS の明暗（Issue #40）— 仮想の X サーバでの開き直し（QLT-013）

設定の置き場を `XDG_CONFIG_HOME=target/xdg-check`（リポジトリの中・確かめた後に消した）にして、Pollock の `results/source.csv` を開いた（2026-10-26）:

| 時点 | 結果 |
| --- | --- |
| 1 回目（設定が無い・`GTK_THEME=Adwaita:dark`） | 既定のダークの配色 `ubuntu-aubergine`・100%・詳細ペインは開く |
| Ctrl+Shift+T・Ctrl+`=` × 2・Ctrl+Shift+U の後に終える | `settings.v1.txt` は `version = 1` / `theme = neutral-light` / `zoom = 125` / `detail = closed` |
| 2 回目（`GTK_THEME` なし） | `neutral-light`・125%・詳細ペインは閉じたまま |

- WSLg の上で施主が配色と文字の大きさを変えて閉じ、開き直して残っていることを確かめた（2026-10-26。設定の置き場は `XDG_CONFIG_HOME` でリポジトリの `target/xdg-wslg` に向けた。作業の中身をプロジェクトの外に出さないため）

## 30. コマンドパレット（Issue #41）— 仮想の X サーバでの確認（QLT-013）

設定の置き場を `target/xdg-check`（確かめた後に消した）にして Pollock の `results/source.csv` を開き、xdotool で送って撮った（2026-10-26）:

| 送ったキー | 画面 |
| --- | --- |
| Ctrl+Shift+P | 窓の上の中央にパレット。空の検索欄に案内文、右端に `8 / 8`。8 つの操作が固定の順で、キーの案内は右寄せ。先頭の候補に選択の色と左の帯。状態の行の右端に `Ctrl+Shift+P でコマンド` |
| `haishoku` | `配色を選ぶ…` の 1 件（`1 / 8`） |
| Enter・↓ × 3 | 配色の段。表だけが `monokai` に替わり、パレットは開いたときの配色のまま。各行に 3 色の見本と `ライト` / `ダーク`、上に `試し中: monokai　Enter で決める・Esc で戻す`、右端に `125 / 125` |
| Esc | パレットが閉じ、元の配色に戻る。設定のファイルは書かれない（試しは残さない） |

- WSLg の上で施主が触って良しとした（2026-10-26。パレットで配色 `monalisa` を選び、設定に残った）

## 31. 選んだ範囲の集計（Issue #42）— 仮想の X サーバでの確認（QLT-013）

設定の置き場を `target/xdg-shot` にして、数の見本（`out/sum.csv`・見出し 1 行 ＋ 5 行・`1,200`・全角の `１２`・空のセル・負の数を含む）を開き、
xdotool で → と Shift+↓ × 4・Shift+→ × 2 を送って撮った（2026-10-26）:

- 状態の行の後ろに `件数 14 · 合計 3,802.00 · 平均 316.833333 · 数でない 2`。手で数えた値と同じ（空でないセル 15 − 1 = 14・数 12・`1,200` と `１２` は数でない・見出しは数えない）
- 状態の行の右端の `Ctrl+Shift+P でコマンド` は残り、左の文言と重ならない
- WSLg の上で施主が触って良しとした（2026-10-26）

## 32. 裏の集計（Issue #43）— 仮想の X サーバでの確認（QLT-013）

100 万行の見本（`out/million.csv`・28 MB・見出し 1 行 ＋ 1,000,000 行 × 4 列・乱数の単価と数量と文字の備考）をリリースの組み立てで開き、
索引を作り終えてから → と Ctrl+Shift+End で 2〜4 列目の 1,000,001 行を選んで撮った（2026-10-26・設定の置き場は `target/xdg-shot`）:

| 時点 | 状態の行の右端 |
| --- | --- |
| 選んで 0.3 秒 | `合計を計算しています 19%（Esc で止める）`（同じ操作の別の回で 22%） |
| 選んで 3 秒 | `件数 3,000,000 · 合計 525,112,271.06 · 平均 262.556136 · 数でない 1,000,000`（備考の列は数でない） |
| もう一度選んで 0.2 秒で Esc | `合計を止めました` |

- 0.5 秒ごとに状態の行を撮ると、選んでから 1.3 秒の画像で結果になり、その後は変わらなかった（3 列 × 100 万行の集計が約 1.3 秒以内・この開発機の WSL2）
- 集計は、パレットの案内の代わりに状態の行の右端に出す（Excel と同じ場所）。左の文言はその全角 1 字手前で切る。1 つのセルに戻すと案内が戻る
- WSLg の上で施主が 100 万行の見本を触って良しとした（2026-10-26・「めっちゃ早い」）

## 33. スクロールバー（Issue #44）— 仮想の X サーバでの確認（QLT-013）

30 列 × 5,000 行の見本（`out/wide.csv`・数字だけ）を開き、xdotool で送って撮った（2026-10-27・設定の置き場は `target/xdg-shot`）:

| 操作 | 画面 |
| --- | --- |
| ↓↓→ と Shift+↓ × 12・Shift+→ × 2 | 縦（右端）と横（下端）の両方が出る。縦の溝は見出しの行の下から、横の溝は行番号の列の右から。溝は面の色、表との間に罫線。つまみは細く、選んだ範囲の強調の色の棒が溝の表側の端に、カーソルの線が溝の幅いっぱいに出る（横では、つまみに重なる所は背景の色） |
| 縦のつまみを押して下へドラッグ | 表が 2,839 行目へ動き、つまみが太く補助の字の色になり、左に「2,839 行目」の札 |
| `--theme monokai` | 暗い配色でも溝とつまみと印が見分けられる |

- WSLg の上で施主が触って良しとした（2026-10-27）

## 34. ドラッグでの範囲選択（Issue #45）— 仮想の X サーバでの確認（QLT-013）

30 列 × 5,000 行の見本（`out/wide.csv`）で、xdotool で 2 列目の本体のセルを押し、押したまま表の下の端より下（状態の行の上）へ動かして 1 秒待って撮った（2026-10-27）:

- 指を止めていても表が下へ流れ続け（62〜78 行目が見えている）、選択は見えている最後の行まで広がり、状態の行の右端に `76 行 × 4 列`
- 離すと右端が `件数 328 · 合計 1,646,473 · 平均 5,019.734756 · 数でない 0` に変わる（82 行 × 4 列 = 328。離すまでに少し流れた）
- WSLg の上で施主が触って良しとした（2026-10-27）

## 35. 離れた範囲を足す選択（Issue #46）— 仮想の X サーバでの確認（QLT-013）

30 列 × 5,000 行の見本（`out/wide.csv`）で、xdotool で送って撮った（2026-10-27）:

| 操作 | 画面 |
| --- | --- |
| ドラッグで 1〜3 列 × 2〜5 行、Ctrl+ドラッグで 6〜8 列 × 7〜10 行、Ctrl+クリックで 2 列 9 行 | 3 つの範囲がそれぞれ選択の色と外周の枠。カーソルは最後に足したセル。行番号と見出しの印と帯は全部の範囲に。横の溝に範囲ごとの棒。右端に `件数 25 · 合計 112,176 · 平均 4,487.04 · 数でない 0`（12 ＋ 12 ＋ 1） |
| 上の 2 つの範囲で Ctrl+C | 右端に `離れた範囲は、行か列が揃っていないとコピーできません`（コピーしない） |
| 1 列目の 2 行と 8 行を Ctrl+クリックで選んで Ctrl+C | 右端に `2 行 × 1 列をコピーしました`（同じ列なので上から詰める） |

- 一度だけの知らせは、状態の行の右端に集計の代わりに出すようにした（左に続けると集計に隠れて読めなかった）
- WSLg の上で施主が触って良しとした（2026-10-27）

## 36. 行全体・列全体の選択（Issue #47）— 仮想の X サーバでの確認（QLT-013）

100 万行の見本（`out/million.csv`）をリリースの組み立てで開き、索引を作り終えてから xdotool で送って撮った（2026-10-27）:

| 操作 | 画面 |
| --- | --- |
| 「単価」の見出しを押す | 列全体が選ばれ、カーソルは最初の行。縦の溝の範囲の棒が溝の全体に。右端は裏の計算を経て `件数 1,000,000 · 合計 499,610,315.06 · 平均 499.610315 · 数でない 0` |
| 続けて「数量」の見出しを Ctrl+クリック | 2 列の選択。`件数 2,000,000 · 合計 525,112,271.06 · 平均 262.556136 · 数でない 0`（Issue #43 で数えた単価と数量の合計と同じ） |

- 最初の撮影で、索引を作り終えた後の知らせのたびにファイルの終わりまでの選択を数え直し、裏の計算が 0% から進まなかった。行の数が決まったときの 1 度だけ数え直すように直し、テストを足した（`later_reports_after_the_index_finished_do_not_recount`）

## 37. 列の番号の行（Issue #48）— 仮想の X サーバでの確認（QLT-013）

見出しの行が無い見本（`out/noheader.csv`・4 行 × 4 列）を開き、xdotool で 4 列目の番号を押して撮った（2026-10-27）: 表の上に `1 2 3 4` の列の番号の行（見出しの行と同じ面の色・行番号の列は空き）。4 列目の全部の行が選ばれ、右端に `件数 4 · 合計 3,350 · 平均 837.5 · 数でない 0`（番号の行は数えない）。

## 38. 列の入れ替え（Issue #49）— 仮想の X サーバでの確認（QLT-013）

30 列 × 5,000 行の見本（`out/wide.csv`）で、xdotool で「列5」の見出しを押して選び、もう一度押して「列1」と「列2」の間へドラッグして撮った（2026-10-27）:

- ドラッグ中は「列1」の右端に強調の色の縦の線（落とす位置）。右端に `離した所へ列を移します（Esc でやめる）`
- 離すと「列5」が 2 番目に移り、列全体で選び直される。状態の行は `5 列目`（元の列の番号）。右端は移した列の集計 `件数 5,000 · 合計 25,057,868 · …`
- WSLg の上で施主が触って良しとした（2026-10-27）

## 39. 読み方を選んで開き直す（Issue #52）— 仮想の X サーバでの確認（QLT-013）

Shift_JIS・縦棒区切りの見本（`crates/app/fixtures/shift-jis-pipe.csv`）を開き、xdotool で送って撮った（2026-10-27）:

| 操作 | 画面 |
| --- | --- |
| Ctrl+Shift+P → `encoding` → Enter → ↑↑ | 2 段目に文字コードの 9 つ。`Shift_JIS（CP932）` に `今の読み方`。`UTF-8` を選ぶと表がその場で UTF-8 で読み直されて文字化けし、上に `試し中: UTF-8　Enter で開き直す・Esc で戻す`、状態の行は `UTF-8 · 縦棒区切り` |
| Esc | 元の画面に戻る（`4 行 · Shift_JIS（CP932） · 縦棒区切り`。索引も元のまま） |
| Ctrl+Shift+P → `delimiter` → Enter → ↓ → Enter | 空白区切りで開き直され、表は 1 列（`コード\|品名\|単価`）。索引が作り直されて `4 行 · Shift_JIS（CP932） · 空白区切り` |

## 40. 見えない文字の印（Issue #53）— 仮想の X サーバでの確認（QLT-013）

全角空白・NBSP・ゼロ幅の空白を含む見本（`out/invisible.csv`）を開いて撮った（2026-10-27）: `A001□`（末尾の全角空白）・`山田□太郎`・`10␣000`（NBSP）・`ゼロ幅¦あり`（U+200B）。普通の空白（`鈴木 花子`）はそのまま。詳細ペインも同じ印で、文字数とバイト数は元の値（`山田　太郎` は 5 文字・UTF-8 で 15 バイト）。最初は NBSP を `⍽` にしたが、本文の字体（Noto Sans CJK JP）に無い字で豆腐になったので `␣` に替えた。

- WSLg の上で施主が見本を開いて印を見て良しとした（2026-10-27）

## 41. 行へ飛ぶ（Issue #54）— 仮想の X サーバでの確認（QLT-013）

100 万行の見本（`out/million.csv`）をリリースの組み立てで開き、xdotool で Ctrl+G と `500000,3` を送って撮った（2026-10-27）: 入力欄の下に `Enter で 500,000 行目 · 3 列目 へ`。Enter で 500,000 行目の「数量」のセルが選ばれ、表がそこまで動き、状態の行と詳細ペインは `500,000 行目 · 3 列目`。

## 42. Windows の実機での最初の起動（Issue #55）— 施主の機械（QLT-013）

`make build-windows` で組み立てた `nene-ledger.exe`（2,754,977 バイト・x86_64-pc-windows-gnu）と見本 4 つを Windows 側の置き場に置いた（2026-10-27 11:49）。

- 20 秒後もファイルは残り、検疫されなかった（Issue #7 の試験用の exe とは違う結果）
- コマンドプロンプトから `nene-ledger.exe wide.csv` で起動して窓が出た。エクスプローラーで CSV を exe の上に落としても起動した（施主）。exe だけを開くとファイルが無いので使い方を出して終わる（窓は出ない）
- 施主が触った結果（2026-10-27）: 自前のタイトルバーと 3 つのボタンが出る・最小化と閉じるが効く・タイトルバーのドラッグで移動・縁でリサイズ・ダブルクリックで最大化・画面の端へのスナップ・字体と大きさと切れ方に違和感なし・矢印と Ctrl+C と Ctrl+Shift+P と Ctrl+G・クリックとドラッグとホイール・Ctrl+C で Excel に貼れる。「すごく性能いい」
- 🔴 見つけた不具合: 最大化の**ボタン**で最大化すると重くなり反応しなくなった（ダブルクリックの最大化は問題なし）。ボタンの動作を状態を借りたまま `ShowWindow` で行い、同期で届く `WM_SIZE` を状態が受け取れず窓の大きさを古いまま覚えていた。`WM_SYSCOMMAND` を積む形に直し、作り直した exe（2,754,714 バイト・12:01）で施主が「直ってる。サクサク動く」と確かめた

## 43. Windows の起動の入口（Issue #56）— 施主の機械（QLT-013）

作り直した exe（12:13）を施主が触った（2026-10-27）: exe をダブルクリックすると「開くファイルを選ぶ」画面が出て、CSV を選ぶと開き、キャンセルで何も出ずに終わる。ドラッグ＆ドロップでもコンソールが出ない。開けないときはメッセージの窓が出る。exe そのものを選ぶと、バイナリがセルに入った表として開いてしまう（文字のファイルかどうかの判別は無い・残るリスク）。

## 44. 文字のファイルでないものの確かめ（Issue #57）

- X11（Xvfb・2026-10-27）: 組み立てた X11 版の先頭 4 KiB（`out/binary-sample.bin`・ELF）を開くと、状態の行の右端に `文字のファイルではないようです（NUL のバイトがある）`
- Windows（施主の機械・14:12 の exe）: exe 自身を選ぶと尋ねる窓が出て、「いいえ」で終わり、「はい」で開いて知らせが出る。CSV は尋ねられずに開く（施主「想定通り」）

## 45. 画面の倍率（Issue #58）— 施主の機械（QLT-013）

作り直した exe（16:32）を施主が触った（2026-10-27）: 125% と 150% の画面で、字・タイトルバー・ボタン・スクロールバー・罫線・カーソルの枠がほかのアプリと同じくらいの大きさ。窓を別の倍率の画面へ動かすと大きさが切り替わり、見かけの大きさが保たれる。画面をまたいだ後も縁のリサイズ・ボタン・スクロールバーのドラッグ・セルのクリックの位置がずれない。150% の画面での最大化ではみ出しも隙間も無い（施主「全部大丈夫そう」）。倍率の計算と 150% の配置は core と application のテスト（`display_scale`・`the_border_and_the_edges_grow_with_the_display_scale`・`the_grid_line_grows_with_the_display_scale`・`the_bars_grow_with_the_display_scale`）

## 46. M1 の行の Windows の実機での確認（Issue #59）— 施主の機械（QLT-013）

試しのファイル 13 個（`out/m1-check/make_samples.py`・Linux の `--dump` で期待を確かめた）と 16:32 の exe で、施主が Issue #59 の手順 1〜15 を通した（2026-10-27）。全部が期待どおり: 題名・値をそのまま見せる・引用の中の改行と区切りと `""`・欠けたセルと増える列・Shift_JIS と UTF-16LE と `\` のエスケープと `;` と `^`・開き直しの試しと Esc・見えない文字の印（Yu Gothic UI と代わりの字体）・100 万行の最初の画面と進み具合と Ctrl+End / Ctrl+G / 選択・横の移動・約 300 MB の閉じない引用符（固まらない）・拡大・配色の切り替えと開き直し・アプリ モードがダークならダークの配色。

- 🔴 見つけたこと: 詳細ペインのバイト数がファイルの文字コードに依らず `UTF-8 で N バイト` だった（施主の画面の写し・UTF-16LE のファイル）。ファイルの文字コードで数えるようにし（core の `TextEncoding::encoded_length`・`encoding_rs` で復号できる全部の 1 字との総当たりのテスト）、作り直した exe（17:42）で施主が `UTF-16LE で 8 バイト`・`Shift_JIS で 12 バイト`・`𠮷田 花子` が `5 文字　UTF-16LE で 12 バイト` を確かめた

## 47. 行全体・列全体・列を移すキーと、キーの一覧（Issue #62・#63）

- X11（Xvfb・2026-11-02・xdotool で Ctrl+Shift+P → `keys` → Enter）: パレットの 2 段目に `25 / 25` の一覧。キーのある操作（`表の先頭に移る  Ctrl+Home`・`行全体を選ぶ  Shift+Space`・`列全体を選ぶ  Ctrl+Space` など）が先に並ぶ。`shift` と打つと `10 / 25` に絞られ、パレットの操作（`選んだ列を左へ移す  Ctrl+Shift+PageUp` など）とパレットに無いキー（`選択を広げる  Shift+Arrow keys`・`押したセルまで選択を広げる  Shift+Click`・`横に動かす  Shift+Wheel`・`前の配色を試す  Ctrl+Shift+Alt+T` など）が両方出る（`out/keys-all.png`・`out/keys-shift.png`）
- キーの割り当ては、一覧の各行を X11 と Windows のキーのテスト（`every_key_in_the_list_is_bound_as_written`）が確かめる

## 48. 列の幅のドラッグ（Issue #64）

- X11（Xvfb・2026-11-02・xdotool）: `screenshot.csv` の見出しの「社員番号」の右の境目（x = 122）を押して x = 242 へドラッグすると、列が 120 画素（半角 15 字）広がり、右の列が押し出されて横のスクロールバーが出る。選択は変わらない（`out/width-drag.png`）。パレットの「列の幅を元に戻す」で開いたときの幅に戻る（`out/width-reset.png`）
- カーソルの形（左右の矢印）は Xvfb の画像に写らないので、application のテスト（`only_a_header_border_shows_the_resize_cursor`）と ui-x11 の `CursorShape` のテストで確かめた。Windows（`WM_SETCURSOR`）は型検査だけ

## 49. 区切りの字を打って選ぶ（Issue #67）

- X11（Xvfb・2026-11-02・xdotool）: `#` で区切ったファイル（`id#name#note` と、値にカンマとセミコロンを含む 3 行）は、判別でカンマ区切りの 2 列に崩れて開く（`out/hash-before.png`）。Ctrl+Shift+P → `delimiter` → Enter → `#` と打つと、候補が「「#」区切り」の 1 つ（`1 / 7`）になり、その場で 3 列に読める（`試し中: 「#」区切り`・`out/hash-trial.png`）。Enter で開き直すと状態の行が `4 行 · UTF-8 · 「#」区切り · LF · 3 列`（`out/hash-after.png`）

## 50. 引用の扱いの表示とシングルクォートの引用（Issue #68）

- X11（Xvfb・2026-11-02・xdotool）: `'` で囲んだファイル（`'Smith, John'`・`'O''Brien'`）は `'` の引用と判別され、値は `Smith, John`・`O'Brien`。状態の行は `4 行 · UTF-8 · カンマ区切り · ' で引用 · LF · 3 列`。Ctrl+Shift+P → `quote` → Enter で 5 つの候補（`5 / 5`）が出て、「シングルクォート（'）で囲む」に `今の読み方` の印（`out/single-quote.png`）。最初の名前（`… '' で ' を書く`）では試し中の案内が右で切れたので短くした

## 51. 公開リポジトリの CI と ruleset（GitHub Issue #1・2026-11-04）

公開リポジトリ `hideyukiMORI/nene-ledger` へ移り（ADR 0021）、`xtask validate-git` を PR のメタデータを読む形に戻した。以下は実行した結果のみ。

| 規則 | 入れた違反・設定 | 実出力・事実 |
| --- | --- | --- |
| GIT-003 | `xtask commit-msg` に件名 `update docs` | `GIT-003: subject must be ...`・終了 1。正しい件名 `build: 公開リポジトリとして置き直す (#1)` は終了 0 |
| GIT-001 / GIT-004 / QLT-012 | `cargo test -p xtask`（92 件） | `pull_request_rejects_draft_missing_close_and_bad_title`（QLT-012 / GIT-001 / GIT-004 / GIT-003 の 4 つが出る）・`pull_request_field_must_start_a_line`（本文の途中の `目的:` は欄ではない）・`pull_request_body_with_a_machine_path_is_rejected`（GIT-005） |
| GIT-002 / GIT-004 | リポジトリ設定 | squash のみ（`merge_commit` / `rebase` 不可）・`delete_branch_on_merge: true`（`gh repo view --json`） |
| GIT-002 / GIT-004 | ruleset `main`（id 26530802・enforcement active・対象 `~DEFAULT_BRANCH`） | `deletion` / `non_fast_forward` / `pull_request`（`allowed_merge_methods: ["squash"]`・会話の解決必須）/ `required_status_checks`（`check`・strict）。`gh api repos/hideyukiMORI/nene-ledger/rulesets/26530802` |
| QLT-005 / GIT-001〜005 | PR #2 の CI `check`（`check.yml` → `make ci`・`ready_for_review` で起動） | 実行 41832653816: `rustc 1.98.0`・`Git conventions passed.`・`git diff --check origin/main...HEAD`・success。手元の `make ci` と同じ出力 |
| GIT-003（CI） | PR #2 のタイトルを `公開リポジトリの CI と ruleset の実測を記録する`（type と `(#N)` 無し）に編集 | 実行 41832778822（`edited`）: `GIT-003: subject must be ... (PR title)`・`make: *** [Makefile:61: validate-git] Error 1`・failure。タイトルを戻して success |

## 52. 判別の候補から選んで開き直す（GitHub Issue #3）— 仮想の X サーバでの確認（QLT-013）

見本 `crates/app/fixtures/screenshot.csv`（7 行・引用の中の改行・欠けたセル）を開き、xdotool で送って撮った（2026-11-04）。この見本は core の判別が確信を持たない（1 位 カンマ・`""` 350、2 位 カンマ・`\"` 299。差が 100 に満たない。app の `the_screenshot_sample_is_opened_with_a_doubt_that_names_the_top_two_scores`）。

| 操作 | 画面 |
| --- | --- |
| 開く | 状態の行に `判別に確信なし（1 位 35%・2 位 29%）· 候補は Ctrl+Shift+P → candidates`（一度だけの知らせ）。表は 1 位のカンマ区切りで、値はそのまま |
| Ctrl+Shift+P → `candidates` → Enter | 2 段目に候補 7 つが点数の順（`7 / 7`）。`カンマ区切り・"" で引用符（RFC 4180）` に `今の読み方 · 35% · 6 列`、次が `カンマ区切り・" で引用・中は \ で逃がす　29% · 6 列`、`カンマ区切り・' で引用　10% · 6 列`、タブとセミコロンの 4 つは `0% · 1 列`。上に `試し中: カンマ区切り・"" で引用符（RFC 4180）　Enter で開き直す・Esc で戻す` |
| ↓ | 表がその場で `\` で逃がす読み方で読み直され（`"二重""` のセルが変わる）、状態の行は `索引を作る準備をしています · UTF-8（BOM） · カンマ区切り · " で引用・中は \ で逃がす · LF · 6 列` |
| Esc | 開いた直後の画面に戻る（撮った PNG が `cmp` でバイト一致） |
| Ctrl+Shift+P → `candidates` → Enter → ↓↓ → Enter | シングルクォートの候補で開き直され、索引が作り直されて `8 行 · UTF-8（BOM） · カンマ区切り · ' で引用 · LF · 8 列`（`"` はセルの値として残る） |

名前が長いときは右の字（印と点数）の手前で切る（application の `a_long_name_is_clipped_before_the_aside`）。試しの案内の行は窓の幅 1024 では末尾が切れる（Issue #52 の読み方の段と同じ・幅 1280 以上なら収まる・残るリスク）。Windows の実機での確認はまだ。

## 53. 左の列の固定（GitHub Issue #4）— 仮想の X サーバでの確認（QLT-013）

20 列 × 30 行の見本（見出し `c01`〜`c20`・値 `r行-c列`・3〜6 字の列）を幅 1024 の窓で開き、xdotool で送って撮った（2026-11-05）。

| 操作 | 画面 |
| --- | --- |
| → → → Ctrl+Shift+P → `freeze` → Enter | 状態の行に `左の 3 列を固定しました（横に動いても残ります）`。`c03` の右に境の線（窓の縁の色・2 画素）。横のスクロールバーの溝は固定した列の分だけ短くならず、つまみが動く列の幅で測られる |
| → × 14（カーソルが `c17` まで） | `c01`〜`c03` は左に残り、その右は `c08` から `c18`（`c04`〜`c07` が隠れる）。状態の行は `2 行目 · 17 列目` |
| Home | カーソルが `c01` へ戻るが横の表示は動かない（`c08` からのまま）。固定した列は常に見えているので動かす理由が無い |
| Ctrl+Shift+P → `unfreeze` → Enter | `列の固定を外しました`。表示の最初の列は `c08` のまま（`c01` のカーソルは隠れ、横のスクロールバーの印が左端に残る） |
| Home | `c01` からの表示に戻る（撮った PNG が開いた直後と `cmp` でバイト一致） |

固定した列の幅が本体の幅（行番号の列を除く）の 2/3 を超えるときは、収まる数まで減らす（application の `freezing_more_than_fits_keeps_room_for_the_scrolling_columns`）。固定した列と動く列のクリックの位置は `frozen_and_scrolled_cells_are_hit_where_they_are_drawn`、横の移動の下限は `scrolling_left_stops_at_the_frozen_columns_until_they_are_unfrozen`、配置は core の `frozen_columns_stay_left_of_the_scrolled_ones` ほか 2 つ。列の入れ替えと幅のドラッグは固定した列でも同じ経路（`visible_columns` を見る）だが、撮っていない。Windows の実機での確認はまだ。

## 54. 判別の標本の境目（GitHub Issue #10）— 仮想の X サーバでの確認（QLT-013）

日本郵便の郵便番号の UTF-8 版（`utf_ken_all.csv`・18.4 MB・124,527 行・BOM 無し）を、直す前（`main` `458bf5f`）と直した後（`main` `a8b247b`）の release の窓で開き、幅 1024 で撮った（2026-11-05）。標本の 65,536 バイト目が字の途中にあるファイル。

| 版 | 画面 |
| --- | --- |
| `458bf5f` | 状態の行が `124,527 行 · Windows-1252 · カンマ区切り · CRLF · 15 列`。4 列目以降が `ãƒ›ãƒƒã‚«ã‚¤ãƒ‰ã‚¦` のように化け、詳細ペインは `Windows-1252 で 5 バイト` |
| `a8b247b` | 状態の行が `124,527 行 · UTF-8 · カンマ区切り · CRLF · 15 列`。`ホッカイドウ`・`サッポロシチュウオウク`・`北海道`・`札幌市中央区` と読め、詳細ペインは `UTF-8 で 5 バイト` |

試験は core の `a_sample_read_up_to_the_read_limit_keeps_a_character_split_at_the_sample_limit` と app の `a_character_across_the_sample_boundary_keeps_the_encoding`。実データの突き合わせは benchmarks 第 2 節、経緯は [research/2026-11-05-quality-sweep](../research/2026-11-05-quality-sweep.md)。Windows の実機での確認はまだ（読む経路は OS に依らない）。

## 55. 三点リーダーの省略（GitHub Issue #7）— 仮想の X サーバでの確認（QLT-013）

`id,memo,short` の 3 行（`memo` は日本語の住所の長い値・英文の長い値・`ちょうど`）を、release の窓（1024×640）で開いて撮った（2026-11-05）。

| 操作 | 画面 |
| --- | --- |
| 開く | `memo` の列は 40 字の幅。`東京都千代田区丸の内一丁目一番一号 丸…`・`This is a fairly long English sentence…`。`ちょうど` と `short` の列の `ok` には `…` が付かない。英文は字体の実際の幅が近似（半角 1）より狭いので、`…` の右に余白が残る（Issue のとおり、幅は近似で数え、矩形での切り取りを残す） |
| `memo` の右の境を x = 420 から 980 へドラッグ | `…` が消え、2 つの長い値が全文で描かれる |

省略は描く文字列だけで、値は変えない（コピーと詳細ペインは全文）。試験は application の `values_that_do_not_fit_end_with_an_ellipsis`・`a_huge_value_is_cut_to_the_cell`（1 MiB の値で頭の 39 字 ＋ `…`）・`values_wider_than_the_column_end_with_an_ellipsis`。固定した列・入れ替えた列も同じ描画の経路（`FramePainter::text`）だが、撮っていない。Windows の実機での確認はまだ。

## 56. 切り詰めた行を示す（GitHub Issue #36・ADR 0018 の決定 2）— 仮想の X サーバと `--dump`（QLT-013）

`id,amount,memo` の 10 行で、3 行目の `memo` だけが 2 MiB の引用のセルのファイルを、release で確かめた（2026-11-05）。

| 操作 | 結果 |
| --- | --- |
| 窓で開き ↓ ↓ → → | カーソルが 4 行目の `memo`。表のセルは `zzzz…`（三点リーダー・Issue #7）。詳細ペインの見出しの行が `memo　4 行目　3 列目　1 MiB で切り詰め（行の全体 2.0 MiB）`（文字数とバイト数の代わり）。本文は読んだ先頭の部分を折り返し、`〈あと 8,453 行〉`。11 行が全部見える（Issue #32） |
| `nene-ledger --dump` | 標準エラーに `nene-ledger: 1 MiB を超えるレコード 1 件は先頭の 1 MiB だけを書いた（最初は 4 行目）`。終了 0（出力は従来どおり）。切り詰めの無い 100 MB の CSV では何も出ない |

コピーは、切り詰めた値の行を含めば `… をコピーしました（うち N 行は 1 MiB で切り詰めた値）`（application の `a_cut_row_says_so_in_the_detail_pane_and_in_the_copy_notice`）。窓では撮っていない。索引を作り終える前は全体の大きさが分からず `1 MiB で切り詰め（行は 1 MiB を超える）`（app の `records_cut_at_the_limit_are_listed_with_their_whole_size`）。Windows の実機での確認はまだ。

## 57. 表の上でセルを直す（GitHub Issue #69・ADR 0026）— 仮想の X サーバでの確認（QLT-013）

`id,name,city` の 3 行（CRLF・2 行目の `name` は引用の `"Sato, Hanako"`）を、debug の窓（1024×640）で開き、xdotool でキーを送って撮った（2026-11-05）。

| 操作 | 画面 |
| --- | --- |
| → で `name` へ、`Kato` と打つ | セルが地の色の欄になり `Kato` とカーソルの棒。詳細ペインも `Kato`。状態の行の右端が `入力中 · Enter 確定 · Esc やめる · F2 編集へ` |
| Enter → ↑ → F2 → ← ← → `Z` | Enter で確定して下へ動き、題名が `● t.csv — NeNe Ledger`。F2 で `Kato` の末尾から、← で欄の中を動き `KaZto`（状態の行は `編集中 …`） |
| Enter → ↓ → Delete | 3 行目の `name` が空になり、詳細ペインが `〈空のセル〉` |
| （開き直して）→ F2 → Alt+Enter → `x` → Tab → Ctrl+C | 欄の中で改行し、詳細ペインに 2 行（`Sato, Hanako` と `x`）。Tab で確定して右へ動く。Ctrl+C の知らせが出る |
| （開き直して）→ F2 → ` Tanaka` | 欄より長い値は頭を飛ばして描き、カーソルの棒が右端に見えたまま（`nako Tanaka▏`） |

確定の 3 通り（見えていた値のまま・原本の値に戻した・それ以外）と、直せない所（列の足りない行・1 MiB で切り詰めた行）は application のテスト（`typing_the_source_value_back_removes_the_edit`・`a_missing_cell_and_a_cut_record_are_not_edited` など）。キーの割り当ては両方の OS のキーのテスト（`every_key_in_the_list_is_bound_as_written`）。

🔴 **正直に:** 画面からの保存（Ctrl+S）はまだ無いので、直した値はファイルに残らない（次の Issue）。Windows の実機・IME の確定前の見え・ダブルクリックでの編集はまだ。選んだ集計（VIEW-14）は原本の値で数える（書き換えを重ねていない）。

## 58. 画面から保存する（GitHub Issue #71・ADR 0026 の決定 6）— 仮想の X サーバでの確認（QLT-013）

`id,name,city` の 3 行（CRLF・2 行目の `name` は引用の `"Sato, Hanako"`）を、debug の窓で開き、xdotool でキーを送った（2026-11-05）。

| 操作 | 結果 |
| --- | --- |
| → F2 ` Jr.` Enter → `Kyoto` Ctrl+S | 状態の行が `保存しました`、題名の `●` が消え、カーソルは 3 行目の `city` のまま。ファイルは `0012,"Sato, Hanako Jr.",Tokyo\r\n` と `0013,Suzuki,Kyoto\r\n` の 2 行だけが変わり、見出しの行・引用・CRLF は元のバイト列のまま（`od -c`・`diff`）。一時ファイルは残っていない |
| ↓ `9` Enter → 外から `printf ... > t.csv` で中身を替える → Ctrl+S | 状態の行が `開いた後にほかのアプリがファイルを変えたので、上書きしませんでした（直した値は残っています）`。題名の `●` は残る。外で書いた中身はそのまま |

保存の後に `--resave` の経路（`ScanBytes` が原本の口を持つように変えた）で、Pollock と実データの置き場の写し 2,740 ファイルを保存し直し、失敗 0・元と違うファイル 0・残った一時ファイル 0（benchmarks 第 4 節と同じ手順・2026-11-05）。

保存の流れ（書き換えが無いときの知らせ・保存中は直せない・成功で差分を空にして同じ位置から読み直す・失敗で差分を残す）は application のテスト、裏の仕事は store の `a_save_job_writes_in_the_background_and_wakes_the_window`・`a_failed_save_job_reports_the_failure_once`。

🔴 **正直に:** Windows の実機（`ReplaceFileW`・Excel が開いているときの止まり方）は未確認。保存の進み具合と中止（SAVE-02）・別名で保存・閉じるときに尋ねる画面はまだ。保存の後は Undo の履歴が無い（UNDO-01 がまだ）。

## 59. 未保存のまま閉じるときに尋ねる（GitHub Issue #73・ADR 0026 の決定 7）— 仮想の X サーバでの確認（QLT-013）

`id,name` の 3 行（CRLF）を debug の窓で開き、xdotool でキーを送り、タイトルバーの × を押した（押して 150 ms 後に離す・2026-11-05）。

| 操作 | 結果 |
| --- | --- |
| ↓ → `zz` Enter → × | 窓の真ん中に `直したセルが保存されていません。閉じる前に保存しますか？` と 3 つのボタン（`保存して閉じる (S)`・`保存しないで閉じる (D)`・`やめる (Esc)`）。窓は閉じない |
| Esc | 尋ねる画面が消え、窓は残る |
| × → S | 保存してから窓が閉じる。ファイルの 3 行目が `2,zz\r\n`（ほかの行は元のまま） |
| （開き直して）↓ `9` Enter → × → D | 保存せずに閉じる。ファイルは変わらない |
| （開き直して）× | 書き換えが無いので、尋ねずにすぐ閉じる |

選び方（Enter・S・D・Esc・ボタンを押す）・保存に失敗したら閉じないこと・保存の途中で閉じようとしたときは application のテスト（`closing_with_edits_asks_and_escape_keeps_the_window`・`a_failed_save_does_not_close`・`closing_while_saving_asks_and_save_closes_after_it` など）。

🔴 **正直に:** 窓の管理者からの閉じる頼み（`WM_DELETE_WINDOW`）は、Xvfb に窓の管理者が居ないので試していない（× のボタンと同じ `close` を通る）。Windows の `WM_CLOSE`（× と Alt+F4）は `make lint-windows` の型検査だけ。

## 60. セルの編集・保存・閉じる・元に戻す — 施主の Windows の実機での確認（GitHub Issue #77・QLT-013）

main `da1f474` の exe（`make build-windows`）を施主の Windows 11 の作業用のフォルダ（OneDrive の同期の外）に置き、`edit-test.csv`（UTF-8・CRLF・見出し ＋ 3 行・2 行目の氏名は `"佐藤, 花子"`）を開いた（2026-11-05）。操作は施主の手、ファイルの中身は WSL から元の写しと `diff` で比べた。

| # | 操作 | 施主の報告と、ファイルの確かめ |
| --- | --- | --- |
| 1 | 「鈴木一郎」のセルで、IME（Microsoft IME）で「やまだ」→「山田」と確定 → Enter | 全部 OK（確定した字がセルに入る・Enter で下へ動く・題名に `●`）。確定前の文字列はセルの外の IME の窓に出る（IMM32 の Issue はまだ・想定どおり） |
| 2 | Ctrl+S | 全部 OK（`保存しました`・`●` が消える・値が残る・固まらない）。ファイルは 3 行目だけが `0013,山田,…` に変わり、引用・CRLF は元のまま。一時ファイルは残っていない（`ReplaceFileW` の実機の確認） |
| 3 | Excel で同じファイルを開いたまま、「田中」→「田中太郎」で Ctrl+S → Excel を閉じてもう一度 Ctrl+S | 全部 OK（1 回目は `ほかのアプリがファイルを開いているので保存できませんでした（直した値は残っています）`・`●` と値が残る。2 回目は `保存しました`）。ファイルは 4 行目だけが変わった（FILE-04 の書く前の確かめ） |
| 4 | F2 → ← ← → `X` → Alt+Enter → `2丁目` Enter・Tab / Shift+Tab / Shift+Enter・Delete | 全部 OK（F2 で末尾にカーソル・途中に挿せる・詳細ペインで 2 行・Alt+Enter で警告の音が鳴らない・Tab で動く・Delete で `〈空のセル〉`） |
| 5 | Ctrl+Z × 3 → Ctrl+Y | 全部 OK（戻したセルへカーソルが動く・`元に戻しました（1 セル）`・保存した「田中太郎」も「田中」に戻せる・Ctrl+Y で戻ると `●` が消える） |
| 6 | 「1200」→「1300」→ × → Esc → Alt+F4 → 「保存して閉じる (S)」を押す | 全部 OK（× と Alt+F4 で尋ねる画面・Esc で残る・押すと保存してから閉じる）。ファイルの 2 行目が `…,1300`、プロセスは終わっていた |

最後のファイルは、元と比べて 3 つのセル（1300・山田・田中太郎）だけが違い、`"佐藤, 花子"` の引用と CRLF は元のまま。

🔴 **正直に:** 確定前の文字列をセルの中に出すこと（IMM32）は未実装。尋ねる画面の「保存しないで閉じる」は実機では試していない（Xvfb の第 59 節だけ）。IME は Microsoft IME だけ。

## 61. IME の確定前の文字列をセルの中に出す — 施主の Windows の実機での確認（GitHub Issue #81・ADR 0026 の決定 4・QLT-013）

PR #82 の枝 `60d59e1` の exe（`make build-windows`）を施主の Windows 11 の作業用のフォルダ（OneDrive の同期の外）に置き、見本の `screenshot.csv` を開いた（2026-11-05）。操作は施主の手で、IME は Microsoft IME。

| # | 観点 | 施主の報告 |
| --- | --- | --- |
| 1 | 表の上で「にほんご」と打ち始めると、セルの中に下線つきで出て、IME の組み立ての窓は出ない | OK |
| 2 | 変換の候補の窓がセルの左下に出る | OK |
| 3 | Enter で確定するとセルに入り、もう一度 Enter で確定して下へ動く | OK |
| 4 | F2 の後に打つと、元の値の後ろに入る | OK |
| 5 | 組み立て中の Esc で組み立てだけが消え、もう一度 Esc で編集をやめる | OK |
| 6 | パレット（Ctrl+Shift+P）で英字が今までどおり打てる | OK |

施主の言葉は「うん、どれもオッケー」〔伝聞：施主の報告〕。

🔴 **正直に:** IME は Microsoft IME だけ。パレットで IME をオンにしたときの見え（確定前の文字列はどこにも出ない）と、欄より長い確定前の文字列は試していない。施主の気づき：列の数が足りない行の「セルが無い」所には書けない（`この行には、この列のセルがありません`）。これは最初の縦切りの作り（`begin_edit` と保存の計画の `NoSuchCell`）で、IME の経路の問題ではない。

## 62. 列の数が足りない行の、セルの無い所に書く（GitHub Issue #83・ADR 0024 の施主の判断 4・5）— 仮想の X サーバでの確認（QLT-013）

PR の枝の debug の exe を Xvfb（1024×640）に出し、`xdotool` で打って Ctrl+S で保存し、ファイルを `od -c` で見た（2026-11-05）。

| # | 元のファイル | 操作 | 保存した後のファイル |
| --- | --- | --- | --- |
| 1 | `id,name,city\r\n1,"Sato"\r\n2,Suzuki,Osaka\r\n` | 2 行目の 3 列目（セルが無い）で `Tokyo` → Enter → Ctrl+S | `id,name,city\r\n1,"Sato",Tokyo\r\n2,Suzuki,Osaka\r\n`（`"Sato"` の引用と CRLF は元のまま・ほかの行はバイト列のまま・状態の行に `保存しました`） |
| 2 | `a,b,c\r\n1\r\n2,x,y\r\n` | 2 行目の 3 列目で `z` → Enter → Ctrl+S | `a,b,c\r\n1,,z\r\n2,x,y\r\n`（間の 2 列目は空のセル。開き直した画面では「セルが無い」の色ではなく空のセル） |

施主の Windows の実機（PR の枝 `8c36482` の exe・作業用のフォルダ）でも確かめた（2026-11-05）。`short.csv`（`id,name,city,memo\r\n1,"Sato"\r\n2\r\n3,Suzuki,Osaka,ok\r\n`）の 2 行目の city と memo、3 行目の memo に施主の手で書いて Ctrl+S。施主の報告は「いいと思う」〔伝聞〕。ファイルは WSL から `od -c` で元の写しと比べた：`1,"Sato",123,123\r\n`・`2,,,1\r\n`。1 行目と 4 行目・`"Sato"` の引用・CRLF は元のまま、一時ファイルは残っていない〔実測〕。

🔴 **正直に:** 区切りがタブの表と、引用の要る値（区切りを含む値）を足すことは core と application のテストだけ（`row_writing`・`save_planning`）。

## 63. 行を足す・消す・戻す（GitHub Issue #95・ADR 0027）— 仮想の X サーバでの確認（QLT-013）

PR の枝の debug の exe を Xvfb（1024×640）に出し、`xdotool` で操作して Ctrl+S で保存し、ファイルを `od -c` で見た（2026-11-05）。
元のファイルは `id,name\r\n1,"Sato"\r\n2,Suzuki\r\n3,Tanaka`（最後の行に終わり方が無い）。

| # | 操作 | 見え・ファイル |
| --- | --- | --- |
| 1 | ↓（`2,Suzuki`）→ パレットで `insert row below` → `9` Tab `Kato` Enter | `2,Suzuki` の下に行が入り、番号は 1〜5 の通し番号。足した行の番号は強調の色 |
| 2 | パレットで `append row` → `10` Enter | 表の末尾に行が入る |
| 3 | Ctrl+Home → パレットで `delete row` | `1,"Sato"` の行が消え、状態の行に `1 行を消しました（Ctrl+Z で戻す）` |
| 4 | Ctrl+S | `id,name\r\n2,Suzuki\r\n9,Kato\r\n3,Tanaka\r\n,10\r\n`。触っていない行はバイト列のまま。終わり方の無かった最後の行の後ろに CRLF を補ってから足した行を書いた（`,10` はカーソルが 2 列目にあったため） |

🔴 **正直に:** キー（ADR 0027 の Ctrl++ と Ctrl+-）はまだ割り当てていない（文字の大きさの Ctrl++ / Ctrl+- とぶつかる・施主に諮る）。Windows の実機ではまだ。Undo / Redo は application のテストだけ。

## 64. 列を足す・消す・戻す（GitHub Issue #99・ADR 0027）— 仮想の X サーバでの確認（QLT-013）

PR の枝の debug の exe を Xvfb（1024×640）に出し、`xdotool` で操作して Ctrl+S で保存し、ファイルを `od -c` で見た（2026-11-05）。
元のファイルは `\xEF\xBB\xBFid,name\r\n1,"Sato, T"\r\n2\r\n`（BOM 付き・2 行目は 1 列だけ）。

| # | 操作 | 見え・ファイル |
| --- | --- | --- |
| 1 | パレットで `insert column right`（カーソルは `id`）→ `40` Enter `35` Enter | `id` の右に空の見出しの列が入り、`40`・`35` が入る |
| 2 | Ctrl+S | `\xEF\xBB\xBFid,,name\r\n1,40,"Sato, T"\r\n2,35\r\n`。BOM・`"Sato, T"` の引用・CRLF は元のまま。1 列だけの行は、足した列まで書き、`name` のセルは「セルが無い」のまま。開き直した画面も同じ |

🔴 **正直に:** キーはまだ（パレットだけ）。足した列の見出しの名前は変えられない（EDIT-04）。列を消す・戻すは application のテストだけ。Windows の実機ではまだ。

## 65. Ctrl++ と Ctrl+- で行と列を足し消しする（GitHub Issue #103・ADR 0020 の施主の判断・ADR 0027）— 仮想の X サーバでの確認（QLT-013）

PR の枝の debug の exe を Xvfb に出し、`id,name` ＋ 2 行の表で `xdotool` のキーを送った（2026-11-06）。

| # | 操作 | 見え |
| --- | --- | --- |
| 1 | Ctrl++（カーソルは本体の 1 行目の `id`） | 上に空の行が入り、番号は 1〜4・足した行の番号は強調の色・`1 行を足しました` |
| 2 | Ctrl+- | 足した行が消える |
| 3 | Ctrl+Space（列全体）→ Ctrl++ | `id` の左に列が入る・`1 列を足しました` |
| 4 | Ctrl+Z × 3 → Ctrl+0 | 開いた直後の表に戻る。Ctrl+0 は文字の大きさを 100% に戻す（行と列は変わらない） |

🔴 **正直に:** JIS の配列の Ctrl+Shift+; と、Windows の実機のキー（`VK_OEM_PLUS`）は試していない（単体テストだけ）。

## 66. 行と列を足し消ししただけの表を保存する（GitHub Issue #107）— 仮想の X サーバでの確認（QLT-013）

直す前は、セルを書き換えずに行か列を足し消しすると、Ctrl+S が「変えたセルが無いので保存しませんでした」になり、閉じるときも尋ねなかった。
PR の枝の debug の exe を Xvfb に出し、`id,name` ＋ 2 行（CRLF）の表で `xdotool` のキーを送った（2026-11-06）。

| # | 操作 | 見え・結果 |
| --- | --- | --- |
| 1 | Ctrl++（カーソルは `id`） | 2 行目に空の行が入る・題名の頭に `●`・`1 行を足しました` |
| 2 | Ctrl+S | `保存しました`・題名の `●` が消える |
| 3 | 保存したファイルを `od -c` | `id,name\r\n,\r\n1,Sato\r\n2,Kato\r\n`（足した行は列の数に合わせた空のセル・改行は原本の CRLF） |

閉じるときの確認と読み方を変えられないことは、application のテスト（`adding_or_removing_rows_and_columns_alone_is_unsaved`）と app の `Viewer::reading_blocked` が同じ `Document::has_unsaved` を使うことで見る。

## 67. 新しい表を開く（GitHub Issue #109・ADR 0028 の決定 2）— 仮想の X サーバでの確認（QLT-013）

PR の枝の debug の exe を `--new` で Xvfb に出し、`xdotool` のキーを送った（2026-11-06）。

| # | 操作 | 見え・結果 |
| --- | --- | --- |
| 1 | 開いた直後 | 題名 `無題 — NeNe Ledger`（`●` 無し）・列の番号の行（1 2 3）・1 行 × 3 列の空のセル |
| 2 | `abc` → Tab → `x` → Enter | 1 列目に `abc`、2 列目に `x`・題名の頭に `●` |
| 3 | Ctrl++ | 上に行が入り 2 行 |
| 4 | Ctrl+S | 保存しない（名前を付けて保存は次の Issue）。端末に `新しい表にはまだファイルが無い` |

保存の中身（BOM 付きの UTF-8・CRLF・カンマ・要るときだけ引用）は app のテスト `a_blank_table_is_planned_as_utf8_with_a_bom_crlf_and_commas` で見る。

## 68. 名前を付けて保存（GitHub Issue #111・ADR 0028 の決定 4・5）— 仮想の X サーバでの確認（QLT-013）

PR の枝の debug の exe を Xvfb に出し、`xdotool` のキーを送った（2026-11-06）。保存したファイルは `od -c` で見た。

| # | 操作 | 見え・結果 |
| --- | --- | --- |
| 1 | `--new` → `id` Tab `0012` Tab `a,b` Enter → Ctrl+S | パレットの欄が開き、初めの値は作業のフォルダ ＋ `無題.csv`。案内 `Enter で、この道筋に名前を付けて保存する（方言と文字コードは今のまま）` |
| 2 | Enter | 題名が `無題.csv — NeNe Ledger`（`●` 無し）・`保存しました`・状態の行の改行は `CRLF`。ファイルは `EF BB BF` `id,0012,"a,b"\r\n` |
| 3 | `rows.csv`（`id,name` ＋ 2 行・CRLF）で `Z` Enter → Ctrl+Shift+S → `other.csv`（既にある）Enter | 欄の下に `このファイルは既にあります。Enter をもう一度で上書き・Esc でやめる`（強調の色） |
| 4 | Enter | 題名が `other.csv — NeNe Ledger`。`other.csv` は `id,name\r\nZ,Sato\r\n2,Kato\r\n`。🔴 `rows.csv` は元のまま（`1,Sato`） |
| 5 | 深いフォルダの道筋 | 欄は頭を `…` で略し、ファイルの名前の側を見せる |
| 6 | 欄で Esc | 何も書かない（ファイルは増えない）・題名の `●` は残る |

🔴 **正直に:** Windows の OS の保存の画面（`GetSaveFileNameW`・`OFN_OVERWRITEPROMPT`）は `make lint-windows` で組み立てを確かめただけで、実機ではまだ開いていない（QLT-013）。

## 69. Ctrl+N で新しい表を新しい窓で開く（GitHub Issue #113・ADR 0028 の決定 1）— 仮想の X サーバでの確認（QLT-013）

PR の枝の debug の exe で `rows.csv` を Xvfb に出し、Ctrl+N を送った（2026-11-06）。

| # | 操作 | 見え・結果 |
| --- | --- | --- |
| 1 | Ctrl+N | 子のプロセス `nene-ledger --new` が起き、`無題 — NeNe Ledger` の窓（1 行 × 3 列）が前に出る。元の窓とプロセスは残る |
| 2 | 子を止める | 親の子の一覧に残らない（`ps --ppid` が空・裏のスレッドが待って引き取った） |

🔴 **正直に:** Windows の実機（`CreateProcessW`・新しい窓が前に出るか）はまだ。

## 70. Ctrl+V で貼る（GitHub Issue #115・CLIP-01 の 1）— 仮想の X サーバでの確認（QLT-013）

PR の枝の debug の exe で `rows.csv`（`id,name` ＋ 2 行・CRLF）を Xvfb に出し、`xclip` でほかのアプリのクリップボードを置いて `xdotool` のキーを送った（2026-11-06）。

| # | 操作 | 見え・結果 |
| --- | --- | --- |
| 1 | `xclip` に `0099\r\n` → ↓ → Ctrl+V | 3 行目の `id` が `0099` になる（`SelectionNotify` を待って受け取った・先頭の 0 を保つ）・題名に `●` |
| 2 | `xclip` に 2 行 × 2 列 → Ctrl+V | 表は変わらない。状態の行に `2 行 × 2 列の貼り付けはまだできません（1 つのセルか、編集中の欄には貼れます）` |
| 3 | `Sato` のセルで Ctrl+C → ↓ → Ctrl+V | 自分が持ち主のクリップボードから `Sato` を貼る |
| 4 | Ctrl+S → `od -c` | `id,name\r\n1,Sato\r\n0099,Sato\r\n` |

🔴 **正直に:** Windows の `CF_UNICODETEXT` の読み取りと、Excel からの貼り付けは実機でまだ。直した値の列の幅は広がらない（`0099` は `0…` と出る。手で打った値と同じ・前からの振る舞い）。

## 71. ダブルクリックでセルを直し始める（GitHub Issue #120・ADR 0026 の決定 1）— 仮想の X サーバでの確認（QLT-013）

PR の枝の debug の exe で `rows.csv`（`id,name` ＋ 2 行・CRLF）を Xvfb に出し、`xdotool` で `Sato` のセルをダブルクリックした（2 度の押しの間 120 ms・2026-11-06）。

| # | 操作 | 見え・結果 |
| --- | --- | --- |
| 1 | `Sato` をダブルクリック | セルが編集の状態になり、カーソルは末尾（欄は末尾が見えるよう `ato｜` を出す）。詳細ペインは `Sato` |
| 2 | `X` → Enter → Ctrl+S → `od -c` | `id,name\r\n1,SatoX\r\n2,Kato\r\n`（続けて直した・置き換えではない） |

🔴 **正直に:** Windows の実機（`WM_LBUTTONDBLCLK`・OS のダブルクリックの間）はまだ。

## 72. ファイル全体で改行の混在を見つける（GitHub Issue #128・OPEN-08）— 仮想の X サーバでの確認（QLT-013）

`id,name` ＋ LF の 20,000 行のあとに CRLF の 3 行を足した 238 KB の表（先頭の 64 KiB の標本には LF しか無い）を Xvfb で開いた（2026-11-06）。

| # | 時点 | 状態の行 |
| --- | --- | --- |
| 1 | 索引を作り終えた後 | `20,004 行 · UTF-8 · カンマ区切り · 改行が混在（CRLF 3 · LF 20,001 · CR 0） · 2 列` |

直す前は標本だけで数えるので `LF` と出る。数え方が参照実装（`Record::terminator`）と同じことは、scan の無作為の入力（`\r`・`\n`・引用・Shift_JIS・UTF-16）の索引の比較のテストが見る（`SparseIndex` の比較に内訳を含めた）。

### 索引の時間（1 GB・10 列・1,222 万行・release・3 回 × 2 巡を交互に）

| 版 | 時間 |
| --- | --- |
| 前（#127 の枝） | 4.78〜4.92 s |
| 後 | 4.22〜4.36 s |

1 バイトごとの比較を足さず、`\r` の後ろの状態でだけ `\r\n` と `\r` を数え、`\n` は終わったレコードの数から引いて出す。遅くはならなかった（速くなった分は、組み立ての並びの違いとみて、改善とは書かない）。最初の版（1 バイトごとに比べる）は 4.92 → 5.15 s で約 5% 遅かった。

## 73. 保存の進み具合と中止（GitHub Issue #132・SAVE-02・ADR 0025 の施主の判断 4）— 仮想の X サーバでの確認（QLT-013）

1 GB・10 列・1,222 万行の CSV を release の exe で Xvfb に開き、索引を作り終えてから列を足して Ctrl+S を押した（2026-11-06）。

| # | 時点 | 状態の行・ファイル |
| --- | --- | --- |
| 1 | Ctrl+S の 6 秒後 | `保存しています… 30%（Esc でやめる）` |
| 2 | Esc の 2 秒後 | `保存をやめました。ファイルは元のままです（直した値は残っています）`・題名の `●` は残る |
| 3 | ファイル | `cmp` で元と同じ・inode も同じ（置き換えていない）・`.nene-ledger-*.tmp` は 0 個 |

書いている途中でやめると、置き換えず一時ファイルを残さないことは store のテスト `a_cancelled_save_job_leaves_the_file_alone` で見る。

🔴 **正直に:** 割合は原本の大きさに対する目安（列を足すと少し越えるので 99% で止める）。Windows の実機はまだ。

## 74. 大きなクリップボード（INCR）を貼る（GitHub Issue #140・CLIP-01）— 仮想の X サーバでの確認（QLT-013）

PR の枝の debug の exe で `rows.csv`（25 バイト）を Xvfb に出し、`xclip` で大きな中身を置いて Ctrl+V を押した（2026-11-06）。`xclip` はこの大きさでは `INCR` で分けて渡す。

| # | クリップボード | 見え・結果 |
| --- | --- | --- |
| 1 | 15 万行 × 2 列のタブ区切り（2.18 MB） | `150,000 行 × 2 列の貼り付けはまだできません…`（全部を受け取って数えた・直す前は何も起きない） |
| 2 | `Z` × 600,000 の 1 つの値 | カーソルのセルに入り、Ctrl+S の後のファイルは 25 − 1 ＋ 600,000 ＝ 600,024 バイト（全部が届いた） |

64 MiB を越える中身を捨てることは ui-x11 のテスト `parts_are_joined_and_too_much_is_dropped` で見る。

## 75. 複数のセルの貼り付け（GitHub Issue #146・#147・CLIP-01・ADR 0029）— 仮想の X サーバでの確認（QLT-013）

PR の枝の debug の exe で `t.csv`（`id,name` ＋ 2 行・CRLF）を Xvfb に出し、`xclip` で `007⇥A⇥x` / `008⇥B⇥y` の 2 行 × 3 列を置いて、最後の行の 1 列目で Ctrl+V を押した（2026-11-06）。

| # | 操作 | 見え・結果 |
| --- | --- | --- |
| 1 | Ctrl+V | 最後の行に `007 A x`、足した 4 行目に `008 B y`。足した 3 列目が出る。状態の行は `2 行 × 3 列を貼りました（1 行と 1 列を足しました）`。貼った範囲を選び、カーソルは左上 |
| 2 | Ctrl+Z | 3 行 × 2 列の元の表。状態の行は `元に戻しました（6 セル）`。カーソルは 3 行目 1 列目 |
| 3 | Ctrl+Y → Ctrl+S | ファイルは `id,name,` / `1,Sato,` / `007,A,x` / `008,B,y`（CRLF）。足した列で短くなった行は空のセルで埋まる（ADR 0024 の施主の判断 4・5）。先頭の 0 は残る |

#2 は、直す前はカーソルが消えた 4 行目に残り、詳細ペインに「カーソルの行は見えている範囲の外」と出た。末尾に足した行を戻すときは Ctrl++ でも同じだった（GitHub Issue #147）。単体のテストは表示を読み直さないので通っていた。今は application のテスト `undoing_rows_added_at_the_end_leaves_the_cursor_on_a_real_row` が、読み直した表示で確かめる。

1 GB の表への 100 万セルの貼り付けの時間と記憶は benchmarks 第 7 節。

## 76. 切り取りと貼り付け（GitHub Issue #149・EDIT-16・ADR 0029 の決定 5・6）— 仮想の X サーバでの確認（QLT-013）

PR の枝の debug の exe を Xvfb に出し、`xdotool` で操作した（2026-11-06）。

| # | 表・操作 | 見え・結果 |
| --- | --- | --- |
| 1 | `c.csv`（見出し `id,name` ＋ `1,Sato` / `2,Kato` / `3,Ito`）で `2,Kato` の 2 つのセルを選んで Ctrl+X | 範囲に点線の枠。状態の行は `1 行 × 2 列を切り取りました（貼るまで元は残ります・Esc でやめる）`。値はまだ変わらない |
| 2 | `3,Ito` の 1 列目で Ctrl+V → Ctrl+S | `2,Kato` が `3,Ito` の所に入り、元の行は空のセル。状態の行は `1 行 × 2 列を動かしました`。ファイルは `id,name` / `1,Sato` / `,` / `2,Kato`（CRLF・`od -c`） |
| 3 | `e.csv`（`1,2` / `3,4` / `5,6`・見出しなし）で Ctrl+X → Esc → 1 つ下で Ctrl+V → Ctrl+S | 枠が消え、ただのコピーとして貼る。ファイルは `1,2` / `1,4` / `5,6`（元の `1` は残る） |

## 77. 検索の画面（GitHub Issue #152・FIND-01・FIND-05・ADR 0030 の決定 1・3・4）— 仮想の X サーバでの確認（QLT-013）

PR の枝の exe を Xvfb に出し、`xdotool` で操作した（2026-11-06）。

| # | 表・操作 | 見え・結果 |
| --- | --- | --- |
| 1 | `f.csv`（見出し `id,city,note` ＋ `1,Tokyo,a` / `2,Osaka,ｔｏｋｙｏ branch` / `3,Kyoto,x`）で Ctrl+F | パレットに探す段。欄の案内は `探す文字（Enter で次・Shift+Enter で前）`、下の行に `Alt+C 大文字小文字を区別しない · Alt+W 部分一致` |
| 2 | `tokyo` と打って Enter → Enter → Enter | 2 行目の `Tokyo` → 3 行目の全角の `ｔｏｋｙｏ branch`（全角半角を区別しない）→ 2 行目の `Tokyo` に戻り、状態の行に `表の端まで探して、反対の端から続けて見つけました` |
| 3 | 当たらない文字で Enter | カーソルは動かず `見つかりませんでした` |
| 4 | release の exe で 1 GB（1,222 万行）の索引を作り終えてから `R12224851` を探す | 2 秒後の状態の行は `探しています… 22%（Esc でやめる）`（画面は動く）。最後の行の 10 列目へカーソルが動き、窓がそこまで動いた。押してから CPU 時間が止まるまで 9.21 / 9.32 / 9.21 s（benchmarks 第 8 節） |

最初の版は、欄の下の行に Enter の案内と条件を全部並べ、パレットの幅から切れた（`Alt+W 部…`）。案内を欄の空のときの文に移した。

## 78. 置換の画面（GitHub Issue #161・#163・#165・FIND-02・ADR 0030 の決定 1・6）— 仮想の X サーバでの確認（QLT-013）

PR の枝の exe を Xvfb に出し、`xdotool` で操作した（2026-11-06）。

| # | 表・操作 | 見え・結果 |
| --- | --- | --- |
| 1 | `r.csv`（見出し `id,city,note` ＋ `1,Tokyo,tokyo tower` / `2,Osaka,` / `3,ＴＯＫＹＯ,Kyoto` / `4,tokyo2,x`）で Ctrl+H、`tok`・Tab・`TYO` | パレットに置換の段。欄に `TYO`、下の行に `探す: “tok”（Tab で替える）`、その下に `Enter 置換 · Alt+A 全部 · Alt+C 大小を区別しない · Alt+W 部分一致` |
| 2 | Enter（カーソルは 1 列目の `1`・当たらない） | 置き換えずに、次に当たる 2 列目の `Tokyo` へ動く |
| 3 | Alt+A | パレットが閉じ、状態の行に `4 セルを置き換えます（Enter で置き換える・Esc でやめる）`。表はまだ変わらない |
| 4 | Enter | `TYOyo`・`TYOyo tower`・`TYOＹＯ`（当たった全角の `ＴＯＫ` だけが替わり、`ＹＯ` は全角のまま）・`TYOyo2`。状態の行に `4 セルを置き換えました（Ctrl+Z で戻す）`、窓の名前に未保存の印 |
| 5 | Ctrl+Z | 4 セルとも元に戻り `元に戻しました（4 セル）`、未保存の印が消える |
| 6 | release の exe で 1 GB（1,222 万行）の索引を作り終えてから、`R12224851` / `Name12` / `Name1` を全部置換 | 1 セル・137,643 セル（`grep -c` と同じ数）・100 万セルを越えるので `100 万セルを越えるので置き換えませんでした（範囲や条件を狭めてください）`。時間と記憶は benchmarks 第 9 節 |

最初の版は、欄の下の行の置き換え方のキーと条件がパレットの幅から切れた（`… · Alt+`）。第 77 節と同じ失敗で、言葉を縮めた（`置き換えて次へ` → `置換`・`大文字小文字を` → `大小を`・置換の段だけ）。

## 79. OS の窓の名前の未保存の印（GitHub Issue #167・WIN-01）— 仮想の X サーバでの確認（QLT-013）

PR の枝の exe を Xvfb に出し、`xdotool` で操作して `xprop _NET_WM_NAME` を読んだ（2026-11-06）。

| # | 操作 | `_NET_WM_NAME` |
| --- | --- | --- |
| 1 | `r.csv` を開いた直後 | `r.csv — NeNe Ledger` |
| 2 | 右へ動いて `9` を打って Enter | `● r.csv — NeNe Ledger` |
| 3 | Ctrl+Z | `r.csv — NeNe Ledger` |

前は開いたときに 1 度だけ付けていて、自前のタイトルバーの `●` が OS の側（タスクバー・Alt+Tab・窓の管理者）に出なかった。同じ日の測りで、OS の窓の名前の `●` を待つ script が 120 s の上限まで待って気づいた。Windows（`SetWindowTextW`）は `make build-windows` と `make lint-windows` まで・実機はまだ。

## 80. core に `regex-automata` を足す（GitHub Issue #171・ADR 0031・ARC-013・CNF-013）

許可を書く前と後で回した（実ファイル・本物の依存・2026-11-06）:

| 検査 | 許可を書く前 | 許可を書いた後 |
| --- | --- | --- |
| CNF-013 | `crates/core/Cargo.toml` に `regex-automata` → `crates/core/Cargo.toml:16 — regex-automata への依存は crates/core/ に許されていない（ARC-002 / ARC-013）`・終了 1 | xtask の許可表（`ALLOWED_DEPENDENCIES` の `crates/core/`）に足す → `規約違反なし` |
| `make deny` | — | `advisories ok, bans ok, licenses ok, sources ok`（`MIT OR Apache-2.0` は既に許可。重複の版なし） |

`cargo tree -p nene-ledger-core -e normal`: `regex-automata` 0.4.18 が `regex-syntax` 0.8.11 だけを連れてくる（`alloc`・`syntax`・`meta`・`unicode`。速い道の `perf-literal-*` を入れないので `aho-corasick`・`memchr` は来ない）。core の `#![no_std]` のまま組み立つ（CNF-007 は変わらず通る）。

release の exe：2,603,088 → 4,180,800 バイト（+1.58 MB）。正規表現を使わない検索の速さ：ASCII でないセルだけの 42 MB で `--find` の CPU 時間を 8 回ずつ交互に測り、main 0.885 s・この枝 0.899 s（ばらつきの中）。

## 81. 正規表現の切り替え（GitHub Issue #173・FIND-03・ADR 0031）— 仮想の X サーバでの確認（QLT-013）

PR の枝の exe を Xvfb に出し、`xdotool` で操作した（2026-11-06）。

| # | 表・操作 | 見え・結果 |
| --- | --- | --- |
| 1 | `d.csv`（見出し `id,date,note` ＋ `1,2026/11/06,a` / `2,２０２５/０１/０２,b` / `3,none,c`）で Ctrl+H・Alt+R・`(\d+` | 置換の段の 2 行目に `Alt+C 大小を区別しない · Alt+W 部分一致 · Alt+R 読めない正規表現`（強調の色） |
| 2 | そのまま Enter | 探さず、状態の行に `正規表現の式が読めないので探しませんでした（Alt+R で文字どおりに）` |
| 3 | 式を `(\d{4})/(\d+)/(\d+)` にして Tab・`$3.$2.$1`・Alt+A・Enter | `06.11.2026` と `０２.０１.２０２５`（全角の日付は組の元の字のまま・`.` は置き換える文字の半角）・`none` は変わらない。`2 セルを置き換えました（Ctrl+Z で戻す）` |
| 4 | release の exe で 1 GB | benchmarks 第 10 節 |

最初の版は、読めない式の印 `正規表現（式が読めません）` がパレットの幅から切れた（第 77・78 節と同じ）。`読めない正規表現` に縮めた。置換の段は案内を 2 行にした（1 行目に置き換え方のキー、2 行目に条件）。

## 82. パレットの案内の長さ（GitHub Issue #175・QLT-013 の取りこぼしを機械に）

同じ日に、パレットの欄の下の案内が幅から切れる失敗を 3 度くり返した（第 77・78・81 節）。どれもスクリーンショットで気づいた。application のテスト `find_and_replace_guides_fit_the_narrowest_palette` が、探す段と置換の段を条件の全部の組み合わせ（大文字小文字・セル全体・正規表現 × 打った文字 `""`・`b`・読めない式 `(b` × 探す段・置換の段の両方の欄＝72 通り）で描き、打った文字を除く全部の字の表示の桁数（全角 = 2）が 64 桁以下であることを見る。

| 試したこと | 結果 |
| --- | --- |
| 読めない式の印を第 81 節で直す前の `正規表現（式が読めません）` に戻す | `74 桁: "Alt+C 大小を区別しない · Alt+W 部分一致 · Alt+R 正規表現（式が読めません）"（Find）` で落ちる |
| 今の `読めない正規表現` | 通る（いちばん長い案内は 64 桁） |

64 桁の根拠：Xvfb の画面写し（Noto Sans CJK JP・倍率 100%）で 1 桁 ≈ 6.6 px。パレットのいちばん狭い幅（480 px）で字を置ける幅 ≈ 444 px ≈ 67 桁。切れた案内は 74・78・83 桁、収まった案内は 64・65 桁。🔴 Windows の字体（DirectWrite）の幅では測っていない。

## 83. 版の表示と「このアプリについて」（GitHub Issue #179・ADR 0032 の決定 6）— 仮想の X サーバでの確認（QLT-013）

PR の枝の exe（2026-11-06）:

| # | 操作 | 結果 |
| --- | --- | --- |
| 1 | `nene-ledger --version` | `NeNe Ledger 0.1.0`・終了 0（`Cargo.toml` の版・`env!("CARGO_PKG_VERSION")`） |
| 2 | Xvfb で Ctrl+Shift+P・`about`・Enter | パレットに `NeNe Ledger 0.1.0` / `Copyright (c) 2026 Hideyuki Mori` / ライセンスの要旨 / `無保証（NeNe Ledger License 1.0・LicenseRef-NeNe-Ledger-1.0）` / `全文は LICENSE、部品の著作権表示は THIRD-PARTY-NOTICES.txt` / リポジトリの URL。どの行もパレットの幅に収まる（64 桁以下をテストで見る） |

Windows の exe の `--version`（コマンドプロンプトに結んで書く）は実機でまだ。`THIRD-PARTY-NOTICES.txt` は配る zip に入れる（次の Issue）。

## 84. 外部クレートの著作権表示の一覧（GitHub Issue #181・ADR 0032 の決定 6）

`make notices` が `cargo tree --target x86_64-pc-windows-gnu -e normal -p nene-ledger` の 23 クレート（`encoding_rs` とその依存・`regex-automata`・`regex-syntax`・`windows` の 12 クレートと、手続きマクロの `syn`・`quote`・`proc-macro2`・`unicode-ident`）について、`Cargo.toml` のライセンスの式と配布元のファイルから `THIRD-PARTY-NOTICES.txt`（32,607 バイト）を作った。選べるものは MIT の本文、`encoding_rs` は `COPYRIGHT` と BSD-3-Clause（`LICENSE-WHATWG`）も、`unicode-ident` は Unicode-3.0 も載せる。23 の節のどれにも著作権の行がある（2026-11-06）。

| 試したこと | 結果 |
| --- | --- |
| 一覧から 1 行（`==== simdutf8 …`）を消して `notices-check` | `ADR 0032: THIRD-PARTY-NOTICES.txt が Cargo.lock の依存と食い違う。…作り直す`・終了 1 |
| `make notices` で作り直す | 消す前と 1 バイトも違わない（`cmp`）・`notices-check` が通る |

## 85. 配る zip（GitHub Issue #183・ADR 0032 の決定 2・3）

`make dist`（`tools/dist.sh`）を手元で回した（2026-11-06・版 `0.1.0-preview.1`）。`notices-check` → `build-windows` → `dist/nene-ledger-0.1.0-preview.1-windows-x86_64.zip`（5,549,555 バイトを展開・10 項目：`nene-ledger.exe` 5,509,175 バイト・`LICENSE`・`THIRD-PARTY-NOTICES.txt`・`README.txt`・`samples/` の見本 4 つ）と `.sha256`。説明書の類は改行を CRLF にした（メモ帳で読めるように）。

タグから GitHub Actions で同じ `make dist` を回して Releases に置く `.github/workflows/release.yml` の初回（2026-11-07・タグ `v0.1.0-preview.1` = `1d7df4d`・run 42242279971）：全部の段が成功（版とタグの一致・`make dist`・プレリリースの公開）。公開物は `nene-ledger-0.1.0-preview.1-windows-x86_64.zip`（1,809,293 バイト）と `.sha256`。落とし直して `sha256sum -c` が OK、10 項目。

🔴 CI の exe（5,501,395 バイト）は、施主が試した手元の exe（5,514,003 バイト）と同じではない（ソースは同じ・mingw-w64 の版が違う）。CI の exe を施主の機械に置き、`--version` が `NeNe Ledger 0.1.0-preview.1`・10 秒後も検疫されないことを確かめた。窓を開いての操作は、手元の exe で施主が確かめた（第 86 節）。

## 86. 検索の欄から置換の欄への切り替え（GitHub Issue #187）— 施主の Windows の実機（QLT-013）

施主が候補の exe（0.1.0-preview.1）で「Ctrl+F で検索、そのあと Ctrl+H で置換、そのあとに Alt+A でコマンドパレットが閉じる」と報告した（2026-11-06）。施主の機械で、私が PowerShell の `WScript.Shell.SendKeys` でキーを送り、`PrintWindow` で窓を撮って再現した（施主が操作している間の 1 回目は、施主の操作と混ざって当てにならなかった・施主「しばらくさわらないからもういちどやって」）。

| # | 操作 | 直す前 | 直した後 |
| --- | --- | --- | --- |
| 1 | 検索の欄で `00` と打って Ctrl+H | パレットが閉じる（同じ欄を開くキーで閉じる扱い） | 置換の欄に切り替わり、`探す: “00”`・置き換える欄を打つ |
| 2 | 表から Ctrl+H で開いた置換の欄 | 探す欄が空（検索の欄の文字は Enter で探したときしか覚えない） | （1 で引き継ぐ） |
| 3 | 探す文字が空のまま Alt+A | パレットが閉じ、何もせず、何も知らせない | 閉じずに探す欄へ戻る（application のテスト） |
| 4 | 置き換える欄に `Z`・Alt+A・Enter | — | 状態の行に `6 セルを置き換えます（Enter で置き換える・Esc でやめる）` → `Z123`〜`Z128`・窓の名前に `●`・`6 セルを置き換えました（Ctrl+Z で戻す）` |

施主がこの直しの候補（`candidate-2`）で手順を試し「うん、できてるよ」（2026-11-07）。ほかの項目（開く・このアプリについて・貼り付けと切り取り・検索と置換・窓の名前の `●`・名前を付けて保存・Ctrl+N・ダブルクリック・保存の Esc）も施主「全部いいと思う」。Alt+ のキーは Steam などが握っていると効かないことがある（施主）。

展開先の exe が施主の開いている窓で使われていて上書きできず、1 度は古い exe を起動していた（`rm` の失敗で手順が止まったのに、続きの起動だけが走った）。新しい候補は別のフォルダ（`candidate-2`）に展開した。

## 87. 当たったセルと字の印・置換の件数をパレットの中に（GitHub Issue #189・ADR 0030 の決定 7）— X11（Xvfb）

2026-11-07（施主は外出中）。debug の exe を Xvfb（1024×480）に開き、`xdotool` でキーを送って `import` で撮った。見本は 5 行 4 列の CSV（`Tokyo Tower`・全角の `ＴＯＫＹＯ Dome`・`全角のＴＯＫ`・引用の中の改行の後ろの `tokyo`・セルに収まらない値の終わりの `tok`）。

| # | 配色 | 操作 | 見えたもの |
| --- | --- | --- | --- |
| 1 | 既定（暗い） | Ctrl+F → `tok` と打つ（Enter は押さない） | 当たった 6 つの字が明るい黄の背景に濃い字。全角の `ＴＯＫ` は 3 字ぶん・改行の印 `¶` の後ろの `tok`・切った値は `…` に印。当たったセルは薄い黄の背景（カーソルのセルは選択の色のまま）。見出しの行（`name`）には付かない |
| 2 | `neutral-light` | Ctrl+H → `tok` → Tab → `X` → Alt+A | パレットは閉じず、1 行目に強調の色で `6 セルを置き換えます · Enter 置き換える · Esc やめる`。表の印は数えた問いのまま |
| 3 | `neutral-light` | 2 の後に Enter | `Xyo Tower`・`XＹＯ Dome` ほか 6 セル。窓の名前に `●`。1 行目は `6 セルを置き換えました · 表で Ctrl+Z で戻す` |

🔴 Windows の実機（DirectWrite の幅で塗る所）はまだ見ていない（QLT-013）。`make lint-windows` は通る。施主の実機で見るまで「Windows で動く」と書かない。

## 88. 全角半角とひらがなカタカナの切り替え（GitHub Issue #199・FIND-06）— X11（Xvfb）

2026-11-07（施主は外出中）。`ガス`・`がす`・`ｶﾞｽ`・`gas` の 4 行を開き、Ctrl+F → Alt+Z → Alt+K。案内の 2 行目が `Alt+Z 全角半角を区別しない · Alt+K ひらがなカタカナを区別する`（既定）から `Alt+Z 全角半角を区別する · Alt+K ひらがなカタカナを区別しない` に変わった。照合そのものの答えは core のテスト（`options_make_the_match_stricter_or_looser`）。Windows の実機はまだ（QLT-013）。条件を設定に残して次の起動でも同じにすること（決定 3）はまだ。

## 89. core の直接の依存に `regex-syntax` を書く（GitHub Issue #223・ADR 0031 の追記・ARC-013・CNF-013）

許可を書く前と後で回した（実ファイル・本物の依存・2026-11-08）:

| 検査 | 許可を書く前 | 許可を書いた後 |
| --- | --- | --- |
| CNF-013 | `crates/core/Cargo.toml` に `regex-syntax` → `` crates/core/Cargo.toml:19 — `regex-syntax` への依存は crates/core/ に許されていない（ARC-002 / ARC-013） ``・終了 1 | xtask の許可表（`ALLOWED_DEPENDENCIES` の `crates/core/`）に足す → `規約違反なし（検査 831 ファイル）` |
| `make deny` | — | `advisories ok, bans ok, licenses ok, sources ok` |

`cargo tree -p nene-ledger-core -e normal`：`regex-automata` 0.4.18 → `regex-syntax` 0.8.11 と、直接の `regex-syntax` 0.8.11（同じ版が 1 つ・配るクレートは増えない）。`cargo build -p nene-ledger-core --target thumbv7m-none-eabi --locked` が通る（`no_std` のまま）。

## 90. 窓の行は見えている列の範囲だけを持つ（GitHub Issue #22・ADR 0033 の決定 1・3・4・BIG-04・BIG-08）

`prlimit --as=536870912`（アドレス空間 512 MiB）の下で、カンマだけの約 1 MiB の行 × 200（210 MB・2 億セル）を release の exe で Xvfb に開いた（2026-11-08・手で 1 回ずつ）：

| 版 | 結果 |
| --- | --- |
| 1 つ前（#231・窓の行は全部の列を持つ） | `memory allocation of 8388608 bytes failed` で落ちる（終了 -6） |
| この実装（見えている列の範囲だけを持つ） | 6.7 s で開き、最大の常駐 83,488 kB |

🔴 これは手の実測で、CI と `make test` は回さない（210 MB のファイルと窓が要る）。ADR 0033 の決定 4 の 1 つ目・2 つ目は planned のまま。3 つ目（窓の列を変えても答えが同じ）は application のテスト `holding_only_the_shown_columns_answers_like_holding_them_all` で active：種を固定した無作為の表 40 × 動き 60 回で、見えているセル（画面の配置から数えた列）・詳細ペイン・カーソルのセルの置換を全部の列を持つ表と突き合わせる。`held_columns` から (1) 左に固定した列を外す (2) カーソルの列を外す、(3) `apply` の後の読み直しをやめる、のどれでも落ちることを確かめた（戻した）。

画面（Xvfb）：20,000 列 × 50 行で行の終わり（20,000 列目）へ飛ぶと、窓を読み直して `r2c19999` などの値と、その列の幅が出る。行の終わりから左へ 30 列動いても値が出る。

## 91. 検索の印・全角半角とかなの切り替え・Ctrl+Enter・正規表現・数万列（GitHub Issue #234）— 施主の Windows の実機（QLT-013）

2026-11-08、main `b726991` の Windows の exe（`make build-windows`）と試しのファイルを施主の機械の試しの置き場（`candidate-1108`・場所は開発機の `CLAUDE.local.md`）に置き、施主が 5 つを確かめた。施主「うん、おおむねいいと思うよ」「全部見た」「引っかかったところはない」〔伝聞：施主の報告・私は画面を見ていない〕。

| # | 項目 | 試したこと | 施主の報告 |
| --- | --- | --- | --- |
| 1 | 当たった所の印（FIND-01・GitHub Issue #189・ADR 0030 の決定 7） | `find-sample.csv`（`ガス`・`がす`・`ｶﾞｽ`・`ＧＡＳ` の 6 行）で Ctrl+F → `ガス` → Enter。当たったセルと字の印（DirectWrite で字の幅を測って塗る `ui-win32` の `text_span`） | 引っかかりなし |
| 2 | Alt+Z / Alt+K（FIND-06・GitHub Issue #199） | 検索の欄で切り替え、案内の 2 行目と当たりの変わり | 引っかかりなし |
| 3 | Ctrl+Enter（EDIT-02・GitHub Issue #203） | 範囲を選んで打ち、Ctrl+Enter で範囲のすべてのセルに書き、Ctrl+Z で 1 手で戻す | 引っかかりなし |
| 4 | 正規表現の検索（FIND-03・GitHub Issue #223） | `regex-1gb.csv`（954,198,463 バイト・benchmarks 第 12 節と同じファイル）で Alt+R → `R1222485\d$` → Enter | 「１秒くらい？」（Linux の Xvfb では 1.60〜1.64 s・benchmarks 第 12 節） |
| 5 | 数万列の表（BIG-08・GitHub Issue #22） | `wide-20000.csv`（20,000 列 × 50 行・値は `r<行>c<列>`）で End で行の終わりへ・左右へ | 引っかかりなし |

メモリの使用量（タスクマネージャー）は見ていない（案内の「記憶」の言い方が伝わらなかった・施主「記憶の意味がよくわからなかった」）。Linux の測りは benchmarks 第 14 節。時間はどれも施主の手応えで、測っていない。

## 92. 読み取り専用に切り替える（GitHub Issue #238・EDIT-13）— X11（Xvfb）

2026-11-08。release の exe で `crates/app/fixtures/screenshot.csv` を開き、Ctrl+Shift+P → `yomitori` → Enter（「読み取り専用を切り替える」）→ `a`。タイトルバーが `ro.csv（読み取り専用） — NeNe Ledger` になり、`a` では直し始めず、状態の行に `読み取り専用です。直すには Ctrl+Shift+P の「読み取り専用を切り替える」で外します` と出た。止める操作の一覧と外した後に直せることは application のテスト `a_read_only_table_refuses_every_change_until_released`（ダブルクリックの守りと貼り付けの守りを外すと落ちることを確かめた）。Windows の実機はまだ（QLT-013）。

## 93. 窓にファイルを落とすと新しい窓で開く（GitHub Issue #243・CLIP-04）— X11（Xvfb）

2026-11-08。release の exe で `first.csv` を開き、XDND の送り手を真似る使い捨ての道具（x11rb 0.14.0・scratchpad・リポジトリには無い）から、`file://<ホスト名>/…/drop%20dir/%E6%9D%B1%E4%BA%AC%20a.csv` と `file:///…/first.csv` の 2 つを落とした。道具の見たこと：`XdndAware = 5`・`XdndStatus` は受け取る（1）で動きは写す・`SelectionRequest` の形は `text/uri-list`・`XdndFinished` は受け取った（1）で写す。落とした後の窓は `東京 a.csv — NeNe Ledger` と `first.csv — NeNe Ledger` が増えて 3 つ（元の窓は残る）。Windows の `WM_DROPFILES` は型と lint だけで、実機はまだ（QLT-013）。

## 94. 読み取り専用・ドラッグ＆ドロップ・Excel が開いているファイル（GitHub Issue #245）— 施主の Windows の実機（QLT-013）

2026-11-08、main `8ef8ed8` の Windows の exe（`make build-windows`）と試しのファイルを施主の機械の試しの置き場（`candidate-1108b`・場所は開発機の `CLAUDE.local.md`）に置き、施主が 3 つを確かめた。施主「うん、全部オッケー」〔伝聞：施主の報告・私は画面を見ていない〕。

| # | 項目 | 試したこと |
| --- | --- | --- |
| 1 | 読み取り専用（EDIT-13・GitHub Issue #238） | Ctrl+Shift+P → `yomitori` → Enter でタイトルバーに「（読み取り専用）」が付き、字を打っても直らず知らせが出る。もう一度切り替えると直せる |
| 2 | ドラッグ＆ドロップ（CLIP-04・GitHub Issue #243） | エクスプローラーから `drop-a.csv`・`drop-b.csv` を一緒に落とすと、それぞれ新しい窓で開き、元の窓は残る |
| 3 | Excel が開いているファイル（FILE-04・GitHub Issue #240） | `drop-a.csv` を Excel で開いたまま NeNe Ledger の窓へ落とすと、新しい窓が読み取り専用で開き、状態の行に「ほかのアプリ（Excel など）が開いているので、読み取り専用で開きました」 |

## 95. 外へ送らず、ほかのプログラムを起こさない（CNF-016・GitHub Issue #249・FR-031・SEC-01・SEC-05）

2026-11-08。CNF-012 の対象の外（scan・store）と Cargo.toml に、本物のファイルで禁じた行を書いて `cargo run -p xtask -- conformance` を回した（書いた行は戻した）：

| 書いた所 | 書いた行 | 結果 |
| --- | --- | --- |
| `crates/scan/src/source.rs`（CNF-012 の対象の外） | `use std::net::TcpStream;` | `CNF-016: crates/scan/src/source.rs:3 — `std::net` は外へ送る経路である（FR-031・SEC-05）` |
| `crates/store/src/saving.rs`（同） | `use std::process::Command;` | `CNF-016: crates/store/src/saving.rs:3 — `std::process::Command` はほかのプログラムを起こす。自分の exe を起こし直す new_window の外で使わない（FR-031・SEC-01）` |
| `crates/ui-win32/Cargo.toml` | `"Win32_Networking_WinHttp",` | `CNF-016: crates/ui-win32/Cargo.toml:39 — `Win32_Networking` は外へ送る機能である（FR-031）` |

`規約違反 3 件（CNF-016）`。戻した後は `規約違反なし（検査 427 ファイル）`。正例・反例は xtask のテスト（`cnf016_catches_sending_out_in_every_crate`・`cnf016_allows_spawning_only_the_own_exe_in_new_window`）。数式を評価しないこと（評価する処理が無いこと）は、数式に見えるセル（`=1+1`・`=HYPERLINK(…)`・`+cmd|…`・`@SUM(…)`・`=WEBSERVICE(…)`）が表とコピーで字のまま残る application のテスト `formula_like_cells_stay_as_text` と、触っていない行は保存でバイト列が同じテスト（KEEP-02）で示す。

## 96. JSON の整形・三点リーダー・列・キー・引用符・判別の候補・改行の混在・OS の文字の大きさ（GitHub Issue #266）— 施主の Windows の実機（QLT-013）

2026-11-08、main `e94f5d5` の Windows の exe と試しのファイル（`check.csv`・`single-quote.csv`・`mixed-eol.csv`）を施主の機械の試しの置き場（`candidate-1108c`・場所は開発機の `CLAUDE.local.md`）に置き、施主が 10 の項目を確かめた〔伝聞：施主の報告・私は画面を見ていない〕。

| # | 項目 | 施主の報告 |
| --- | --- | --- |
| 1 | 見えない文字の印の控えめな色（VIEW-05・GitHub Issue #261） | 「うーん、カラーのテーマのせいかな？薄い色かわからないな。よく見ると若干薄いかも？」→ 色の選び方を見直す |
| 2 | 詳細ペインの JSON の整形（VIEW-07・GitHub Issue #247） | 「出る」 |
| 3 | 三点リーダー（VIEW-17） | 「なってる」 |
| 4 | 列の幅と順のドラッグ（VIEW-02） | 「変わる」 |
| 5 | 左の列の固定（VIEW-01） | 「のこる。でも、狭めてlongだけ表示にした後広げてもdata列が出ない。出す方法が無い」→ GitHub Issue #265（Xvfb で再現した） |
| 6 | キーだけの操作（A11Y-01：Shift+Space・Ctrl+Space・Ctrl+Shift+PageUp / PageDown・キーの一覧） | 「大丈夫」 |
| 7 | 引用符の扱い（OPEN-05：シングルクォートを選んで開き直す） | 「OK」 |
| 8 | 判別の候補（OPEN-02） | 「OK」 |
| 9 | 改行の混在の知らせ（OPEN-08） | 「OK」 |
| 10 | OS の文字の大きさ（A11Y-03・GitHub Issue #263・「テキストのサイズ」を大きくして開き直す） | 「OK」 |

## 97. 印の中間の灰色と、固定した後に窓を広げること（GitHub Issue #271）— 施主の Windows の実機（QLT-013）

2026-11-08、main `476c5cb` の Windows の exe と `check.csv` を施主の機械の試しの置き場（`candidate-1108d`・場所は開発機の `CLAUDE.local.md`）に置き、施主が 2 つを見直した〔伝聞：施主の報告〕。

| # | 項目 | 施主の報告 |
| --- | --- | --- |
| 1 | 見えない文字の印を字の色と背景の中間の灰色で描く（VIEW-05・GitHub Issue #269）。本物の `→`・`¶` はふつうの濃さ | 「見える」 |
| 2 | 2 列目まで固定し、狭い窓で long 列まで右へ動いてから広げると、memo と data が戻る（VIEW-01・GitHub Issue #265） | 「大丈夫」 |

## 98. 2 行の見出しと、OS の高コントラスト（GitHub Issue #277・#275）— 施主の Windows の実機（QLT-013）

2026-11-08、main `5af6ea6` の Windows の exe と `two-header-rows.csv`（前書き 1 行 ＋ 2 行の見出し）を施主の機械の試しの置き場（場所は開発機の `CLAUDE.local.md`）に置き、施主が 2 つを見た〔伝聞：施主の報告〕。

| # | 項目 | 施主の報告 |
| --- | --- | --- |
| 1 | パレットの「見出しの行を選ぶ…」で「2〜3 行目が見出し」を選ぶと、2 行とも上に固定され、詳細ペインの見出しが「売上 / 今年」になる（OPEN-11・ADR 0034・GitHub Issue #277） | 「OK」 |
| 2 | OS の高コントラストを有効にして起動すると、高コントラストの配色で開く（A11Y-02・GitHub Issue #275） | 「OK」 |

## 99. 前書きの行・任意の区切りの字・影と角丸（GitHub Issue #281）— 施主の Windows の実機（QLT-013）

2026-11-08、main `d530458` の Windows の exe と `preamble.csv`（前書き 2 行 ＋ 見出し）・`tilde.csv`（`~` 区切り・セルに `,` `;` `|`）を施主の機械の試しの置き場（場所は開発機の `CLAUDE.local.md`）に置き、施主が 4 つを見た〔伝聞：施主の報告〕。`tilde.csv` の手順は先に Xvfb で通した。

| # | 項目 | 施主の報告 |
| --- | --- | --- |
| 1 | 前書きの 2 行が字も行番号も薄く、見出しが上に固定され、開いた直後のカーソルがデータの 1 行目にある（OPEN-11・GitHub Issue #273） | 「OK」 |
| 2 | `~` は判別されず 1 列に並び、パレットの「区切りを選んで開き直す…」で `~` を打つと 4 列に分かれ、セルの `A,B`・`C;D`・`E\|F` はそのまま、状態の行は「「~」区切り」（OPEN-01・Issue #67） | 「OK」 |
| 3 | 最大化ボタンに指を乗せたままにすると Snap Layouts が出る（WIN-05） | 「でない」→ GitHub Issue #282 |
| 4 | 窓の周りの影と角の丸み（WIN-06・Issue #55） | 「OK」 |

## 100. Windows 11 の Snap Layouts（GitHub Issue #282・WIN-05）— 施主の Windows の実機（QLT-013）

2026-11-08、第 99 節の 3 で Snap Layouts が出なかった。施主の機械では、ほかのアプリ（エクスプローラー・メモ帳）では出る〔伝聞：施主の報告〕。原因を探すため、main `dd302ea` から試しの exe を作り（リポジトリには入れていない）、施主の機械の試しの置き場で施主が見た。

| 試し | 変えたこと | 施主の報告 |
| --- | --- | --- |
| A | 窓の部品の上で `TrackMouseEvent` を呼ばない | 出ない（指を外すとボタンの色は消える） |
| B | `TrackMouseEvent` に `TME_HOVER` も頼む | 出ない |
| 記録 | 窓の手続きに届いたメッセージを全部ファイルに書く | 出ない。最大化ボタンの上で 3.6 秒止めた間、`WM_NCHITTEST` は毎回 9（`HTMAXBUTTON`）を返し、`WM_NCMOUSEMOVE`（wparam 9）と `WM_SETCURSOR`（当たり 9）は全部既定の手続きに渡っていた。窓の型は `0x04CF0000`（`WS_OVERLAPPEDWINDOW` ＋ `WS_CLIPSIBLINGS`） |
| C | `DwmExtendFrameIntoClientArea`（上の枠を 1 画素中身へ広げる）を呼ばない | **出た**。影と角丸は「いいと思う」 |

当たり判定とメッセージの渡し方は Microsoft の説明どおりで、違いは DWM の枠を中身へ広げるかだけだった。GitHub Issue #282 で C と同じ変更を入れた（ui-win32 の `decorate`）。Windows 11 は角丸（`DWMWA_WINDOW_CORNER_PREFERENCE`）の窓に影を付けるので、影は残る。Windows 10 の影は確かめていない。

## 101. 保存先のロックと置き換えの再試行 — Windows の上の単体テスト（GitHub Issue #336・FILE-04・ADR 0025 の施主の判断 3）

`make test-windows`（WSL の相互運用で Windows 11 の上で直に走らせる・GitHub Issue #211）で、`adapters-windows` の `file_replacing` の試験を走らせた（2026-11-09・積んだ枝 #335 の上）。

| 試験 | 何を確かめたか | 結果 |
| --- | --- | --- |
| `an_unheld_file_is_replaced` | 掴まれていない原本は `ReplaceFileW` で一時ファイルの中身に置き換わり、一時ファイルは無くなる | ok |
| `a_file_held_without_sharing_stays_and_is_reported_locked` | ほかのアプリが共有の指定なし（`share_mode(0)`）で掴んでいる原本は、再試行（50・100・200・400・800 ms）の後に `Locked`。原本は元のまま、一時ファイルも残る。放せばもう一度で置き換わる | ok |

`nene_ledger_adapters_windows` の 7 件が 1.56 秒で通った（再試行の待ちの合計 1.55 秒と合う・時間は試験では見ていない）。

🔴 **正直に:** Excel そのものでの確かめは第 60 節の 3（2026-11-05・施主の実機・書き始めない確かめと閉じてからの再保存）。新しい知らせの文言（「閉じてから Ctrl+S · 別名は Ctrl+Shift+S」）は実機でまだ見ていない。

## 102. 見出しの名前の変更と範囲の枠のドラッグ — Windows の exe の自動操作（GitHub Issue #496・#498・#503・EDIT-04・EDIT-17）

2026-11-16（施主は外回り）。main `59745cf` の `make build-windows` の exe を Windows 11 の上で起こし、`tools/winui.ps1` で窓にマウスと字とキーを送り、`PrintWindow` で撮り、保存したファイルを WSL から比べた。窓は 1280×800・100%。見本は 4 列 × 5 行の UTF-8・CRLF（引用のセルと `""` を含む）。

| # | 操作 | 見たこと | 結果 |
| --- | --- | --- | --- |
| 1 | 見出し `name` を押して離し、2 度目の押し（`WM_LBUTTONDBLCLK`） | 見出しのセルが欄になり、名前の全部が選ばれている。本体のカーソルは動かない | ok |
| 2 | `氏名` と打つ（`WM_CHAR`） | 欄が `氏名` に置き換わる | ok |
| 3 | Tab | 確定して、隣の `住所` の見出しが欄になる。窓の名前に `●` | ok |
| 4 | `所在地` と打って Enter | 見出しが `氏名`・`所在地`。左に書き換えの帯 | ok |
| 5 | Ctrl+S | `●` が消える。**見出しは `氏名`・`所在地` のまま**（直す前は保存で前の名前に戻っていた）。ファイルは 1 行目だけが `id,氏名,所在地,備考` に変わり、ほかの行は元のバイト列 | ok |
| 6 | 2〜3 行目の `氏名`〜`所在地` をドラッグで選ぶ | 範囲が選ばれる | ok |
| 7 | 範囲の下の辺を押して、2 行下へ動かす | 落とす先（4〜5 行目）に実線の枠。選択は変わらない | ok |
| 8 | 離す | 値が 4〜5 行目へ動き、元は空のセル。落とした先が選ばれる | ok |
| 9 | Ctrl+S | ファイルは `001,,,"a,b"`・`002,,,`・`003,山田 太郎,東京都千代田区,0012`・`004,佐藤 花子,大阪府大阪市,"x ""y"""`（触っていないセルの引用はそのまま） | ok |

- 途中で見つけたこと：欄の中の選んだ字の地が、字より短い（`name` の 4 字のうち 3 字ぶんほど）。欄のカーソルの棒と選択の地の横の位置を、字の幅の見積もり（半角 1・全角 2）で決めているため（X11 より Windows の比例の字体でずれが大きい）。直すのは GitHub Issue #505。
  - 直した（GitHub Issue #505・main の次の exe）：欄のカーソルの棒・選択の地・確定前の文字列の下線を、UI が測った字の送り幅（`CharAdvances`）で置く。同じやり方で撮り直し、`name` の全部を選んだ地が字の幅と合うこと、`William (will) Smith` と打った後と、F2 で `東京都千代田区` の続きに `あAb漢` と打った後の棒が最後の字のすぐ右にあることを見た（X11 の Xvfb でも同じ）。
- 道具を作る途中の失敗も残す：(1) Windows PowerShell 5.1 は BOM の無い UTF-8 のスクリプトを CP932 として読み、日本語のコメントで `param` が壊れた（BOM を付けた）。(2) 日本語を引数で渡すと WSL → `powershell.exe` の間で壊れ、壊れた字が表のセルに入った（符号位置で渡す `uni:` を足した。保存はしていない）。(3) `PostMessage` を文字セットの指定なしで呼ぶと ANSI 版になり、`WM_CHAR` の字が下位の 1 バイトに切られた（`PostMessageW` を名指しした）。(4) 2 度目の押しは `WM_LBUTTONDOWN` を 2 回ではなく `WM_LBUTTONDBLCLK`（窓の類が `CS_DBLCLKS`）。

🔴 **正直に:** 自動操作で見たのは、操作の結果の画面と保存したファイルまで。**マウスのカーソルの形（枠の上の四方の矢印）・枠の掴みやすさ（2 画素）・IME での日本語の入力・Ctrl を押して掴む写し・Esc でやめること・125% / 150% の見え**は見ていない。施主の実機の確認（QLT-013）として残る。

## 103. 閉じない引用符の読み方を選んで開き直す — 仮想の X サーバと Windows の exe の自動操作（GitHub Issue #511・OPEN-15・ADR 0018 の決定 2・3）

2026-11-16（施主は外回り）。PR の枝の exe（X11 は debug を Xvfb 1024×640、Windows は `make build-windows` の exe を `tools/winui.ps1` で）。見本は `id,name,memo` ＋ 4 行の CRLF で、3 行目が `2,"Kato,broken`（引用符が閉じない）。

| # | 操作 | 見え・結果（X11 と Windows で同じ） |
| --- | --- | --- |
| 1 | 開く | データ 2 行。2 行目の `name` に、残りの全部（`Kato,broken¶3,Ito,fine¶4,Abe,last¶`）。状態の行は `データ 2 行（見出し 1 行） · 27 バイト目の引用符が閉じていません（最後の行）`（1024 幅でも切れずに出る） |
| 2 | パレット（F1）で `unclosed` → Enter | 「閉じない引用符の読み方を選んで開き直す…」の段。`終わりまでを 1 つのセルにする（既定・RFC 4180）`（今の読み方）と `閉じない引用符を文字として読む（その先はふつうに切る）` |
| 3 | `literal` → Enter | 同じ窓で読み直し、データ 4 行。`2 / "Kato / broken`・`3 / Ito / fine`・`4 / Abe / last`。状態の行は `データ 4 行（見出し 1 行） · 27 バイト目の閉じない引用符を文字として読んでいます · UTF-8 · カンマ区切り · …` |
| 4 | 3 行目の `memo` を `FIXED` に直して Ctrl+S | ファイルは `3,Ito,FIXED` だけが変わり、壊れた行 `2,"Kato,broken` を含むほかのバイトは元のまま（期待のバイト列と `cmp` が一致） |

- 途中で直したこと：最初は知らせの後ろに「（最後の行・Ctrl+End）」と足したが、1024 幅の状態の行では知らせごと落ちて「…」になった（状態の行は、収まらなければ後ろの項目から落とす・GitHub Issue #409）。文言を「引用符が閉じていません（最後の行）」に縮め、前と同じ幅に収めた。
- 文字として読んだ後も、索引は閉じなかった引用符の位置を覚えている。最初の版ではその位置に「最後まで閉じていません（最後の行）」と出て、文字として読んでいるのに嘘になった（壊れた所は 3 行目）。読み方で文言を分けた。

**追記（GitHub Issue #519・同じ日）：壊れた所の行へ飛ぶ。** 索引が閉じなかった引用符の行の番号を覚えるようにし、同じ見本に 1 行足したファイル（6 行）で確かめた（X11 と Windows の exe）。

| # | 操作 | 見え・結果 |
| --- | --- | --- |
| 5 | 開く | 状態の行は `データ 2 行（見出し 1 行） · 3 行目の引用符が閉じていません（27 バイト目）` |
| 6 | 開いてすぐ、パレットで `unclosed` → ↓ → Enter（「閉じていない引用符の行へ飛ぶ」） | カーソルが 3 行目へ |
| 7 | 文字として読み直す → パレットから同じ操作 | 状態の行は `3 行目の閉じない引用符を文字として読んでいます`。カーソルが 3 行目（`2 / "Kato / broken`）へ |

- 最初の版は、開いた直後（表にまだ 1 度も操作していない）や読み直した直後に飛べず、「閉じていない引用符は見つかっていません」と出た。表が「最後に意図を取り込んだときの窓」を覚えていて、まだ無かったため。Windows の exe の確かめで見つけ、窓を合成ルートから渡すように直した（Xvfb の最初の確かめでは、先に Ctrl+End を押していたので気づかなかった）。

🔴 **正直に:** 巨大なファイルでの読み直しの時間は見ていない。施主の実機の確認はまだ。閉じない引用符が 2 つ以上になる入力は、引用の規則上ありえないと後で分かった（1 つ目が終わりまで閉じないなら、後ろの引用符は全部 `""` の対で、文字として読み直しても対は閉じる・GitHub Issue #538 を「入れない」で閉じた）。なので、言う行と飛ぶ先は 1 つで足りる。

## 104. 列の数が違う行と、列・範囲に限った検索と置換 — Windows の exe の自動操作（GitHub Issue #317・#338・#411・#513・OPEN-14・FIND-01）

2026-11-16（施主は外回り）。main `78f31e8`（#513 は PR の枝）の `make build-windows` の exe を Windows 11 で起こし、`tools/winui.ps1` で操作して撮り、保存したファイルを WSL から比べた。X11 では前から Xvfb で確かめてあり、「Windows の実機はまだ」と書いていた分。

| # | 見本と操作 | 見え・結果 |
| --- | --- | --- |
| 1 | `sku,name,note` ＋ 4 行（2 行目は 4 セル・3 行目は 2 セル）を開く | 列の数が違う 2 行の行番号が注意の色と帯。足りないセルは市松。状態の行は `データ 4 行（見出し 1 行） · 列の数が違う行 2（F8）` |
| 2 | F8、もう一度 F8 | 3 行目（4 セルの行）、次に 4 行目（2 セルの行）へ。状態の行は `列の数が違う行 1 / 2（F8）` のように何番目かを言う |
| 3 | `name` の列を選んで（Ctrl+Space）Ctrl+H → `free` → `FREE` → Alt+A | 当たりの印は `name` の列だけ（`note` の `free` には付かない）。`3 セルを置き換えます`・`“free”→“FREE” 3 セル` |
| 4 | Enter → Ctrl+S | ファイルは `name` の 3 つだけが `FREE`。`note` の `free` と、4 セルの行・2 セルの行の形は元のまま |
| 5 | 6 行の表で `city`〜`memo` の 3〜5 行目を選んで Ctrl+F → `tokyo` | 欄に `範囲：3〜5 行目 × city〜memo（2 列）`。印は範囲の中の 2 つだけ（範囲の外の 2 行目・7 行目の `Tokyo` には付かない） |
| 6 | Enter 3 回 → Ctrl+H → `TOKIO` → Alt+A → Enter → Ctrl+S | 範囲の中を回る。`2 セルを置き換えます`。ファイルは範囲の中の 2 つだけが `TOKIO` |

🔴 **正直に:** 自動操作で見たのは、操作の結果の画面と保存したファイルまで（第 102 節と同じ限り）。札を押して条件を切り替えること・IME で探す文字を打つこと・大きなファイルでの裏の検索の進み具合は見ていない。FEATURES の状態は変えていない（施主の実機の確認を待つ）。

## 105. 形式を変えて書き出す — 仮想の X サーバと Windows の exe の自動操作（GitHub Issue #547・#549・SAVE-03・JP-05・ADR 0036）

2026-11-16（施主は外回り）。PR #550 の枝の exe（X11 は `target/debug`、Windows は `make build-windows`）を、Xvfb（1024×640）と Windows 11 で起こして操作し、書いたファイルを WSL から比べた。Windows は `tools/winui.ps1`（OS の画面を押す `dialog:` を足した）。

見本：`番号,名前,メモ` ＋ `0012,"東,京",`・`3,大阪,波～`（Shift_JIS・CRLF）と、それに `4,𠮷野家,😀` を足した UTF-8・LF の表。

| # | 操作 | X11（Xvfb） | Windows |
| --- | --- | --- | --- |
| 1 | Ctrl+Shift+P → `export`（`kakidasu` でも）→ Enter | 「形式を変えて書き出す…」が 1 件。段は窓の上のまま開き、4 つの面（文字コード・区切り・改行・引用符）と「この形式で書き出す…」。値は今のファイルの形式（Shift_JIS（CP932）・カンマ・CRLF・要るときだけ） | 同じ |
| 2 | Enter・←・→ で値を替える | 選んでいる面の値だけが替わる。案内の行は「Enter か ← → で値を替える · 今のファイルは変えません」 | 同じ |
| 3 | 書き出す行で Enter | パレットの欄に `…/sjis-書き出し.tsv`（タブを選んだので `.tsv`）と「Enter で書き出す（形式）」 | OS の画面「書き出す先 — NeNe Ledger」（`dialog:title` で読んだ） |
| 4 | Enter（Windows は既定のボタン） | `sjis-書き出し.tsv` は BOM 付き UTF-8・タブ・CRLF・全セルを `"` で囲む（空のセルも `""`）。元の `sjis.csv` は 44 バイトのまま同じ。題名は `sjis.csv` のまま。状態の行「書き出しました（UTF-8（BOM） · タブ · CRLF · 引用符 すべてのセル） · 今のファイルはそのままです」 | 同じ（書いた 75 バイトが X11 と同じ） |
| 5 | UTF-8 の表でセルを 1 つ直してから、Shift_JIS へ書き出す | 書き出す先は作られない。カーソルが 4 行目 2 列目（`𠮷野家`）へ移り、状態の行「Shift_JIS（CP932） で表せない字のセルが 2 個あるので、書き出しませんでした（最初のセルへ移りました）」。未保存の印 ● は付いたまま | 同じ（直さずに試した） |
| 6 | 書き出す先に今のファイルの道筋を打つ | 欄は開いたまま「書き出す先が今のファイルと同じです。別の名前を選んでください（書き出していません）」 | 見ていない（OS の画面の欄に打つ自動操作をしていない） |
| 7 | 書き出す先に既にあるファイルを打つ | 「このファイルは既にあります。Enter をもう一度で上書き・Esc でやめる」。Esc でやめると何も変わらない | 見ていない（OS の画面が尋ねる） |

🔴 **正直に:** 見たのは小さな表だけ。大きなファイルでの時間・進み具合の割合・Esc でやめることは、画面では見ていない（やめる道は保存と同じ `SaveJob`・store のテスト）。Windows の OS の画面で名前を打ち替えること・上書きの問い・同じファイルを選んだときの断りは、テスト（`start_exporting` が `SameAsSource` を返す）だけで、画面では見ていない。IME・手応えは施主の実機。

### Windowsの同名原本拒否と既存出力の上書き（2026-12-03・GitHub Issue #611）

第105節の6・7をWindows release `4df6748` で補った。専用の原本はBOM付きUTF-8の `a,b` と `"x",y`（CRLF）、既存出力は別の識別用テキスト。`tools/winui.ps1` を基に、操作対象プロセスの前面ダイアログだけを撮影・操作した。

| 操作 | 確認した結果 |
| --- | --- |
| 書き出し先へ原本と同じパスを指定→Windows上書き確認で「はい」 | 製品が「書き出す先が今のファイルと同じです。別の名前を選んでください（書き出していません）」と拒否。原本15バイトは不変 |
| 既存出力を指定→既定Enter（「いいえ」）→ファイルダイアログを取消 | 原本と既存出力の全バイト不変 |
| 再度既存出力を指定→上書き確認で明示的に「はい」 | 出力はBOM付き `a,b\r\nx,y\r\n` の13バイトと一致。原本の引用符を含む15バイトは不変 |
| 実行行を選んで通常のEnterキー送信 | 「書き出す先 — NeNe Ledger」のファイルダイアログが開いたまま待ち、Escで取消可能 |

最初の連続した仮想キーの自動操作は意図した選択位置・待機点にならず既定名へ書き出したため、段階ごとに撮影し、実行行のクリックで6・7を検証し直した。通常のEnterキー送信ではダイアログ待機を確認した。製品の入力不具合と断定しない。製品コードは不変で、同名拒否・保存の既存単体検証を再利用。IME・倍率・手応え、大容量書き出しの取消は今回の確認に含めない。

### Windowsで大容量の書き出しを中断する（2026-12-03・GitHub Issue #613）

同じWindows release `4df6748` で既存の954,198,463バイト・約1,222万行の合成CSVを開き、UTF-8・カンマ・CRLF・すべてのセルを引用する形式で専用の出力先へ書き出した。既存のファイルダイアログを存在確認してから操作し、処理中表示を撮影してEscで中断した。

- 新規出力：状態の行に「書き出しています…（Escでやめる）」が出ている間に中断。「書き出しをやめました。書き出す先は作っていません」と表示し、出力・一時ファイルとも存在しないことを確認。
- 既存出力：識別用の22バイトの内容を置き、ネイティブ上書き確認で明示「はい」を選んだ後、処理中にEscで中断。既存出力の全バイトは不変で、一時ファイル残留なし。
- 元CSVのSHA-256は確認後も `5093919ab2298a17e86dc57cda88053ac1465feded8589f223a9698f8f8a42cc` で一致。原本と既存出力を途中の内容で置き換えていない。
- 数値の割合は今回の撮影では表示されず、処理中表示と中断結果を確認した。所要時間、任意の時点での中断、完了と同時の競合、ネットワーク保存は測定・検証していない。製品コード不変。`git diff --check` と `make ci` 成功、既存SaveJobの単体検証は再利用。

## 106. 開いている間の外からの変更と、F5 の読み直し — 仮想の X サーバと Windows の exe の自動操作（GitHub Issue #551・FILE-01・ADR 0039）

2026-11-16（施主は外回り）。PR #553 の枝の exe を、Xvfb（1024×640）と Windows 11 で起こした。見本は `id,name` ＋ 3 行。開いた後に、WSL から同じ道筋へ別の中身（`extra` の列を足した 4 行）を書き、窓を前面に戻した（Xvfb は `xdotool windowfocus` でルートの窓と行き来、Windows は別の窓を起こしてから `tools/winui.ps1` の `keys:` で前面に戻す）。

| # | 操作 | X11（Xvfb） | Windows |
| --- | --- | --- | --- |
| 1 | 3 行目へ動いてから、外で書き換えて、窓を前面に戻す | 表は前のまま。状態の行「ファイルが外で変わりました · F5 で読み直す」 | 同じ |
| 2 | ↓ | カーソルは動かない。知らせは出たまま | 同じ |
| 3 | F5 | 新しい中身（3 列・4 行・`BETA`）。カーソルは同じ行と列。「読み直しました（読み方は同じ）」。行の数の表示も 4 行に変わる | 同じ |
| 4 | セルを 1 つ直してから、外で書き換えて、前面に戻す | 「ファイルが外で変わりました · 直した値は残っています · 捨てて読み直すなら F5」 | 見ていない |
| 5 | F5、もう一度 F5 | 1 度目は「直した値を捨てて読み直すなら、もう一度 F5（ほかのキーでやめる）」。2 度目で読み直し、未保存の印が消える | 見ていない |
| 6 | 外でファイルを消して、前面に戻して F5 | 「読み直せませんでした（ファイルを開けません）。表は前のままです」 | 見ていない |

🔴 **正直に:** 4〜6 は X11 だけ（規則は application と合成ルートで、UI の違いは「前面に来た」を伝える所だけ）。大きなファイルの読み直し（索引の作り直しの間の見え）・ネットワークの置き場・同期のフォルダは見ていない。窓が前面のまま外から変わると、次に前面に来るまで気づかない（ADR 0039 の残る穴のとおり）。書き換えを残す道は無い（GitHub Issue #552）。

## 107. 列の分割と結合 — 仮想の X サーバと Windows の exe の自動操作（GitHub Issue #554・EDIT-08・ADR 0037）

2026-11-16（施主は外回り）。PR #555 の枝の exe を、Xvfb（1024×640）と Windows 11 で起こした。見本は `id,氏名,日付` ＋ `1,山田 太郎,2026/11/16`・`2,鈴木 花子 ジュニア,2025/1/5`・`3,佐藤,2024/12/31`。

| # | 操作 | X11（Xvfb） | Windows |
| --- | --- | --- | --- |
| 1 | `氏名` の列で Ctrl+Shift+P → `bunkatsu`（`split column`）→ Enter | 段が開く。欄は空で、案内「Enter で右に列を足す（元の列は残る）· Tab で分け方：文字どおり」と「打つと、見えている行の分け方をここに見せます」 | 同じ |
| 2 | 空白を打つ | 見本 3 行：`山田 太郎 → 山田 ｜ 太郎`・`鈴木 花子 ジュニア → 鈴木 ｜ 花子 ｜ ジュニア`・`佐藤 → 佐藤`。見本の行に選んだ色は付かない | 同じ |
| 3 | Enter | `氏名` のすぐ右に `氏名 1`・`氏名 2`・`氏名 3`。`氏名` は元のまま。足した列に追加の印。「列を分けて、右に 3 列を足しました（元の列は残っています · Ctrl+Z で戻す）」。未保存の印が付く | 同じ |
| 4 | `日付` の列で、Tab を 1 回（正規表現）→ `[/]` | 見本 `2026/11/16 → 2026 ｜ 11 ｜ 16`。Enter で `日付 1`〜`日付 3` | 見ていない |
| 5 | Tab を 2 回（固定幅）→ `2,2` | 見本 `2026 → 20 ｜ 26` | 見ていない |
| 6 | 2 列を選んで（Ctrl+Space → Shift+→）→ `join columns` → 区切りを打って Enter | 選んだ範囲のすぐ右に 1 列。見出しは `日付 1 ＋ 日付 2`、値は `2026-11`。「2 列をつないで、右に 1 列を足しました…」 | 同じ（`氏名 1 ＋ 氏名 2`・`山田_太郎`） |
| 7 | Ctrl+S | ファイルに、足した列が元の列の右に並ぶ。元の列の値は変わらない | 同じ（`1,山田 太郎,山田,太郎,山田_太郎,,2026/11/16`） |

🔴 **正直に:** 小さな表だけ。10 万行に近い表での時間と記憶・上限を超えたときの断り方は、画面では見ていない（断り方は列の複製と同じ道）。Ctrl+Z で戻ることはテストだけ（画面では見ていない）。IME で区切りを打つこと・手応えは施主の実機。

### Windowsの正規表現・固定幅・Undo・上限（2026-12-03・GitHub Issue #604）

Windows release `0595861` を `tools/winui.ps1` で操作し、第107節の未確認境界を補った。分割の製品コードは#554から不変。

| 操作 | 確認した結果 |
| --- | --- |
| 日付列で分割→Tabで正規表現→`[/]` | `2026/11/16`・`2025/1/5`・`2024/12/31` の見本が年・月・日に分かれ、確定後も一致 |
| 固定幅へTabを2回→`2,2` | `山田AB太郎 → 山田 / AB / 太郎`、`鈴木C → 鈴木 / C`、`佐藤 → 佐藤`。全角も1字で数え、残りを最後の列へ |
| 各分割の確定→Ctrl+Zを1回→Ctrl+Y→Ctrl+S | 1回のUndoで元の3列へ戻り、Redoで復元。保存は両方とも全バイトが期待値と一致。元の引用符・エスケープ・BOM・CRLFと末尾改行なしを保つ。固定幅で短い値の追加列は空セル |
| 100,001データ行＋見出しで分割を開く | 段を開く前に拒否し、列は増えず原本全バイト不変。知らせは共通の「行が多すぎるので複製しませんでした（100,000 行まで）」で、分割と文言が一致しない点はGitHub Issue #605へ分離 |

上限の最初の自動操作は、段が開くと仮定して送った`/`が通常のセル編集に入ったため、Undoで戻してから拒否直後を撮り直した。保存はしていない。10万行に近い表の時間とメモリ、IME、倍率、人の手応えは未確認のまま。文書変更のみで既存の分割・保存の単体検証は再利用し、同じテストを繰り返していない。

### 共通の拒否文言を分割・結合にも合わせる（GitHub Issue #605）

`RowsNotice::TooMany` / `Unread` は複製と列分割・結合で共有しているため、複製だけを指す文言を「行が多すぎるため、この操作はできません（100,000 行まで）」「行を読めなかったので、操作を中止しました」に揃えた。呼び出し元と上限・状態遷移は不変。

- `cargo test --locked -p nene-ledger-application status_line::tests::`：既存表示テスト21件成功。
- `cargo clippy --locked -p nene-ledger-application --all-targets -- -D warnings`、`cargo fmt --all --check`、`make ci`、`git diff --check`：成功。
- Windows releaseビルド後、同じ100,001データ行の表で分割を開き、修正後の上限拒否文言・未保存印なし・原本不変を確認。読込失敗文言は共通呼び出し元の静的照合で確認し、WindowsでI/O失敗を注入したとは扱わない。
- 文言とコメントだけの修正。依存・スキーマ・抑制追加なし。独立した保存や分割の単体検証は、動作不変なので再利用した。

## 108. 列数の検査の件数と移動先から前書きを除外する（GitHub Issue #556）

2026-12-02。ADR 0038 の既存経路の調査で、`RaggedFold` は前書きを数えない一方、`FindFold` が前書きを
列数不一致として選ぶ不整合を確認した。列数の問いだけ前書きを除外し、通常の値検索は前書きを引き続き探す。

- 修正前に `cargo test --locked -p nene-ledger ragged_navigation_excludes_preamble_and_every_header_row` を実行し、
  期待する本文のレコード 4 に対して前書きのレコード 0 に当たり失敗することを確認した（いずれも 0 始まり）。
- 修正後の `cargo test --locked -p nene-ledger find_fold::tests` は 5 件成功。
  前後の検索・前書き・複数の見出し行・通常検索の保全を、読み取りの塊 1・2・100 行で確認した。
- `cargo test --locked -p nene-ledger ragged_fold::tests` は 3 件成功。同じ見本の本文の不一致が 2 件で、
  前書きと見出しを含まないことを、塊 1・2・6 行で確認した。
- `cargo clippy --locked -p nene-ledger --all-targets -- -D warnings` と `make fmt-check conformance` は成功
  （規約検査 485 ファイル）。テスト補助関数の参照渡しと `Option` の扱いの lint 指摘を直した後の結果。
- FR-023 / ARC-001 / QLT-008 を自己レビューした。依存・保存・スキーマ・抑制の追加は無い。
- Linux 上の対象テストの記録であり、Windows の実機や画面操作の確認ではない。構造検査一覧と元の行の編集
  （ADR 0038・VALD-01・EDIT-14）は未実装のまま。機能状態・規則の強制状態は変更しない。

---

## 109. 構造上の問題を種類ごとに一覧して巡る（GitHub Issue #558・ADR 0038 の決定 1・2）

2026-12-02。対象規則は FR-023 / VALD-01 / ARC-001 / ARC-011 / QLT-001 / QLT-008 / QLT-013。

- core の閉じた集合 `StructureProblem` と、app の共通判定 `structure_inspection::has_problem` を背景集計と検索が共有する。引用符は既存の `RowShape` / `scanning::trails_closing_quote`、不正バイトは既存の `decode().malformed()` を用い、パーサーを増やさない。
- `StructureFold` は既存の `RaggedFold` を置き換える。4種類を一度の走査で数え、同じ種類は1レコード1件、異なる種類はそれぞれ1件。状態行は全種類の合計を表示する。不要になった列数の問題の位置配列は除去した。
- 一覧から最初の該当行へ移り、F8 / Shift+F8 はその種類を巡る。見出し内の引用符・不正バイトも対象とし、固定表示の見出しの行番号を通知して次へ続ける。値の検索範囲は構造検査を狭めない。
- 未検査・検査中・失敗・未保存・外部変更は0件と区別。読み方のプレビュー中は元の文書の背景結果を保留し、保存・読み直し後に再検査する。
- `WindowRecord::is_truncated()` の行は部分から全体を推論せず、未検査の件数を表示する。長い行の全体を流し読みして診断する実装と、元の行を直す EDIT-14 は残件。

検証記録:

| 対象 | 実行・結果 |
| --- | --- |
| 4種類の件数と移動先 | `cargo test --locked -p nene-ledger structure_`：7件成功（初回）。不正バイトと正当な U+FFFD、UTF-16、閉じない引用符を文字として読む設定、複数の問題が同じ行にある入力、1 MiB 超の切り詰め、見出し・前書き。塊1 / 2 / 100で一致 |
| 分割検索の結合 | `cargo test --locked -p nene-ledger structure_tests::split_navigation`：1件成功。48レコードを1 / 7 / 19 / 48行に分け、各種類の前後の検索結果を結合して逐次検索と一致 |
| Windows上の単体テスト | `cargo test --locked --no-run -p nene-ledger-application -p nene-ledger --target x86_64-pc-windows-gnu` で作成したテストexeをWSL相互運用で直接実行。app の `structure_tests::`：5件、application の `structure_`：6件成功。列編集とUndoの修正後はapplicationだけを再ビルド・再実行 |
| 文書と一覧の状態遷移 | `cargo test --locked -p nene-ledger-application structure_`：6件成功。初回検査前の列編集とUndo、保存後の再検査、失敗・未保存・外部変更、見出しを巡る検索、値の検索範囲からの独立、一覧の状態別文言 |
| 既存の値検索と列数検索 | `cargo test --locked -p nene-ledger find_fold::tests`：5件、`cargo test --locked -p nene-ledger-application find_scope::tests`：4件、`cargo test --locked -p nene-ledger-application ragged`：6件成功（合計表示への変更後は該当する文書テスト1件を再実行して成功） |
| 既存パレット | `cargo test --locked -p nene-ledger-application palette_`：43件、`cargo test --locked -p nene-ledger-application command_palette::tests`：34件成功 |
| 規約 | `cargo clippy --locked -p nene-ledger --all-targets -- -D warnings`、`make fmt-check conformance`：成功（491ファイル）。依存追加・`#[expect]` 追加なし |
| X11（Xvfb） | BOM付きUTF-8、見出し2列、正常20行、列不足・閉じた引用符後の文字・不正バイト・未閉鎖引用符を含む25レコード。パレットの `problems` → 一覧で列数2 / 未閉鎖1 / 不正バイト1 / 引用符後1を確認。「読めないバイト」を選ぶと24行目、F8で一周して同じ行、Shift+F8でも同じ行。原本のバイト一致を確認 |

初回の検証はWindowsの画面・IME・倍率・施主の実機確認の代わりではない。公開する版は作っていない。過去の検証の再利用は、変更していない値検索・パレットの経路に限定する。

2026-12-03追記（GitHub Issue #597・VALD-01・QLT-013）：Windowsのexe（`59f2290`）で、X11と同じ25レコードの見本を操作した。

- パレットの`problems`で列数2件・未閉鎖引用符1件・不正バイト1件・引用符後の文字1件を表示。件数はX11と一致した。
- 「文字コードで読めないバイト」を選んで24行目へ移動。F8とShift+F8の両方で同じ行へ周回し、端から続けて見つけた案内を確認した。
- 操作後に原本を全バイト比較して一致。製品コード・依存・スキーマ・抑制追加なし。既存の対象単体テストと静的検査を再利用する。
- 長い行の検査は第114節が証拠で、このWindows操作では通常の長さの見本だけを確認した。IME・倍率別の見え・施主の手応えは未確認。



## 110. 元の1レコードを詳細ペインで直して保存する（GitHub Issue #560・ADR 0038 の決定 3〜5）

2026-12-02。EDIT-14 / OPEN-15 / FR-003 / FR-005 / FR-023 / ARC-001 / ARC-011 / UNDO-01。

- `Reader` が既存のレコード読み取りと復号を使い、`CellEditor` / `TextEdit` の詳細ペインに原本の文字を出す。`Records` / `value` で今の方言のセル数を表示し、Enterで確定、Alt+Enterで改行、Escで取り消す。
- `CellPatch` は既存の余計なセルの除去を一般化した履歴の手。差分は `CellEdits` の Text / Absent のまま。引用符だけの修正も明示したTextを保ち、通常編集のUndoで失わない。分割した追加行とセル差分を一手に束ねる。
- 原本で観測した幅と、現在も有効な書き直しの幅を分ける。Undoで表示用の幅が残っても、追加行の保存に空セルを補わない。分割した短い行は末尾Absentで長さを保つ。
- 元の行の確定後は表示の再読込要求を保持し、Enter以外のF8・再選択・保存先キャンセルでも合成ルートが消費する。分割Undoでは残る元の行へカーソルを戻す。
- 同じ行の未保存変更・列の並び変更・追加行は保存を案内。切り詰めは閉じない引用符を文字として読む設定、不正バイトは文字コードの選び直しを案内する。保存は既存の計画・一時ファイル・置換経路だけを使う。

| 対象 | 実行・結果 |
| --- | --- |
| 再分割・編集・保存の回帰 | `cargo test --locked -p nene-ledger-application raw_record_`：11件成功。無変更・Esc、引用符だけの修正と後続編集のUndo、複数行の一手Undo/Redo、短い行・空行、他の行のバイト保全、末尾改行なしの行を空にする操作、既存追加行があるときの拡張Undo、F8・SaveAs後の再読込。末尾空行の消失と引用符修正の消失は修正前に失敗を再現 |
| 原本の読み取り | `cargo test --locked -p nene-ledger raw_record_`：3件成功。BOM・引用符・区切り・内包CRLF、UTF-16・Shift_JIS、不正バイト、1 MiB超の切り詰め |
| Windows上の単体テスト | `cargo test --locked --no-run -p nene-ledger-application -p nene-ledger --target x86_64-pc-windows-gnu` 相当を各パッケージで実行して作成したexeをWSL相互運用で直接実行。application の `raw_record_`：11件、app の `raw_record_`：3件成功 |
| 直接影響する既存経路 | `cargo test --locked -p nene-ledger-application save_planning::tests`：18件、`edit_history::tests`：4件、`trim`：4件、`rows_`：56件成功。行の論理幅と追加行表示を変えたため、行追加・貼付・Undoの境界を含む。`palette_`：43件中検索期待値1件を追加コマンドに合わせ、該当 `palette_search::tests::closer_matches_come_first` の再実行1件成功 |
| 規約 | `cargo clippy --locked -p nene-ledger-application -p nene-ledger --all-targets -- -D warnings`、`cargo run --quiet --locked -p xtask -- conformance`：成功（495ファイル）。依存追加・スキーマ追加・`#[expect]`追加なし |
| X11（Xvfb） | BOM付きUTF-8・2列、閉じた引用符の後ろに文字がある1行と正常20行。`raw` → 元の文字 → 3セルの注意色 → 2セルで注意色解除 → Enter → Undo / Redo → Ctrl+S。続けてAlt+Enterで短い行へ分割 → F8で確定 → 表示の行追加 → Ctrl+S。いずれも実ファイルを照合し、他の20行のバイト一致を確認 |
| 独立レビュー | 読み取り専用でデータ変更境界をレビュー。末尾空行、確定後の再読込、Undo後の保存幅、分割Undoの移動先を指摘・修正し、対象回帰で確認 |

初回検証時点ではWindowsの画面・IME・倍率は未確認。長い行の全体検査と外部変更後の救済仕様（#552）は別件。公開する版は作っていない。確認済みの検証は実装が変わらないPR・統合時に再利用する。

2026-12-03追記（GitHub Issue #596・EDIT-14・QLT-013）：Windowsのexe（`59f2290`）を画面から操作した。元レコード編集と保存計画の実装は第110節の検証から不変で、製品コードは変更していない。

- X11と同じBOM付きUTF-8・壊れた引用符の1行と正常20行で、`raw`から詳細ペインに原文を開いた。`a,b,c`で3セルの注意表示、`"x",ok`で2セルに戻り注意色が解除されることを確認。
- Enter確定→Undoで元の値へ戻る表示→Redo→Ctrl+Sを操作。引用符を修正した行と、引用符・エスケープを含む未編集20行をファイル全体のバイト比較で確認した。
- 再び`raw`を開き、`one,two`→Alt+Enter→`three`→F8で確定。表に短い追加行が現れ、Ctrl+S後は `b'"one",two\nthree\n'` を保存した。末尾に余計な空セルを足さず、他の20行は生バイト一致。
- 本節の両OSの単体テストと静的検査を再利用。Windowsの画面操作で確認した範囲と、未確認のIME・倍率・施主の手応えは分ける。依存・スキーマ・抑制追加なし。


---

## 111. Shift_JIS書き出しの前に往復で変わる字を知らせる（GitHub Issue #562・ADR 0036 の決定 6）

2026-12-02。JP-02 / SAVE-04 / FR-023 / FR-003 / ARC-001 / QLT-013。

- core の `shift_jis_roundtrip::has_risk` がCP932とJISで写しの異なる6組と、円記号・オーバーラインを閉じた集合で判定する。表せない字の検査と同じ表の走査で対象セル数を数え、表せない字があれば先に拒む。
- 警告の初期選択は取消。続行の明示後も保存先の印を保ち、外から変わった先には書かない。確認を次の書き出しへ持ち越さない。既存の一時ファイル・置換経路だけを使い、Ctrl+Sは変えない。
- 検査中の「保存して閉じる」と警告の取消が競合しても、閉じる待機を解いて操作を再開する。閉じ終えた窓は再開しない。

| 対象 | 実行・結果 |
| --- | --- |
| 判定 | `cargo test --locked -p nene-ledger-core shift_jis_roundtrip`：1件成功。14字と通常の文字・ASCIIの区別 |
| 状態・集計・表示 | `cargo test --locked -p nene-ledger-application roundtrip_`：6件成功。編集・追加・見出しを含むセル単位の集計、取消・続行、編集ロックと閉じる競合。閉じる待機が残る回帰は修正前の失敗を再現 |
| 書き出し | `cargo test --locked -p nene-ledger exporting::tests`：6件成功。新規先・既存先とも確認前は変更なし、明示続行、再度の警告、確認中の保存先変更拒否、表せない字の優先、原本不変 |
| 関連境界 | application の `palette_`：44件、`export_planning::tests`：6件成功 |
| Windows上の単体テスト | `cargo test --locked --target x86_64-pc-windows-gnu -p nene-ledger -p nene-ledger-application --no-run` 後、生成したexeをWindowsで直接実行。app `exporting::tests`：6件、application `roundtrip_`：6件成功 |
| 静的検査 | `cargo clippy --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger --all-targets -- -D warnings`：成功。依存・スキーマ・`#[expect]`の追加なし |
| X11（Xvfb） | 波ダッシュ側の字と円記号・オーバーライン・マイナスを含む2セルで警告を表示。取消後の編集、明示続行の実ファイル、再書き出し時の再警告、確認中の保存先変更拒否、元ファイルのバイト一致を確認 |
| 独立レビュー | 読み取り専用。閉じる待機の競合を指摘・修正し、再確認で追加指摘なし |

初回検証時点ではWindowsの警告画面・IME・倍率は未確認。文字の一覧・置換候補は未実装。別件の短い追加行の書き出し幅は #563。成功済みの検証は実装が変わらないPR・統合時に再利用する。

2026-12-03追記（GitHub Issue #594・JP-02・QLT-013）：Windowsのexe（`59f2290`）を画面から操作した。#592の保存開始時の修正を含むが、書き出しと往復警告の実装は`a3495ae`から不変。この記録では製品コードを変更していない。

- BOM付きUTF-8の見本（`id,memo`、`1,～`、`2,¥‾−`）をShift_JISへ書き出すと「読み戻すと字が変わる可能性：2セル」を表示。警告中は出力ファイルがない。
- 既定選択でEnterを押すと取消となり、出力は作られない。再度書き出し、下の「字が変わる可能性を確認して書き出す」を選ぶと初めて作成する。
- 出力全体を `b"id,memo\n1,\x81\x60\n2,\\~\x81\x7c\n"` と比較して一致。元ファイルもBOMを含む全バイトが不変だった。
- 続行後の次の書き出しでも同じ2セルの警告が再表示され、Escで取消。確認を次の書き出しへ持ち越さず、出力も作られない。
- 単体テストと静的検査は本節の結果を再利用。書き出し・警告の実装は不変。Windows GUI用ビルドは成功したが既存の`corrupt .drectve at end of def file`警告1件あり。IME・倍率別の見え・施主の手応えは未確認。依存・スキーマ・抑制追加なし。

---

## 112. 分割して追加した行の短さを書き出しでも保つ（GitHub Issue #563）

2026-12-02。KEEP-05 / FR-003 / FR-005 / ARC-001 / ADR 0036 の決定4。

`export_planning::Exporter::added_rows` が `CellEdits::added_width` を使い、追加行ごとに列を列挙する。明示したAbsentと未編集の空セルを分け、列変更時の表示列数を原本の列番号と比較しない。末尾Absentのある行だけ欠けた範囲を除き、通常追加行の空セルは保つ。

- 修正前に `raw_split_added_rows_keep_short_empty_and_extended_shapes` が失敗：`x` が `x;;`、空1セルが `;;` となり、表幅より右の `far` が落ちた。
- 独立レビューが通常追加行の列削除の退行を指摘。`ordinary_added_rows_keep_empty_cells_after_column_removal` で空2セルが空1セルへ縮む失敗を再現し、原本列の上限を明示したAbsentの行に限定して修正。再確認で追加指摘なし。
- `cargo test --locked -p nene-ledger-application export_planning::tests`：9件成功。短い行・空1セル・表幅外の値、列挿入と削除、通常追加行、既存の方言変換・往復・文字検査を含む。
- `cargo test --locked -p nene-ledger-application --target x86_64-pc-windows-gnu --no-run` 後、生成exeをWindowsで直接実行（`export_planning::tests`）：同じ9件成功。
- `cargo clippy --locked -p nene-ledger-application --all-targets -- -D warnings`：成功。
- X11（Xvfb）：3列の原本の行を詳細ペインで3セル・1セル・空1セルへ分割し、保存せず書き出した。実ファイルは `one,two,three` / `x` / `""` の各行を保ち、原本のバイトは不変。

Windowsの画面は今回未確認。依存・スキーマ・`#[expect]`追加なし。成功済みの検証は実装が変わらないPR・統合時に再利用する。

---

## 113. 書き出し中の保存して閉じるを原本の保存へつなぐ（GitHub Issue #566）

2026-12-02。FR-003 / ARC-001 / ADR 0036 の決定3。

書き出し中に「保存して閉じる」を選んだ場合、成功後は未保存の編集を既存の `DocumentEffect::Save` / `SaveAs` へ渡す。未保存の編集が無ければ閉じる。失敗・取消では閉じる待機を解いて編集を残す。閉じる取消・破棄済みの状態は変更しない。

- `closing_during_export_failure_preserves_edits_and_releases_the_wait` は修正前に `AfterSave` が残る失敗を再現。
- `cargo test --locked -p nene-ledger-application closing_during_export`：追加4件成功。通常保存へ進んでから終了、新規表の保存先選択と取消、書き出し失敗・取消、閉じる取消・破棄・未編集の終了を確認。
- applicationの `export`：21件、`closing_`：7件成功。通常の書き出しで差分を消さないこと、従来の保存中の閉じる動作も維持。
- `cargo test --locked -p nene-ledger-application --target x86_64-pc-windows-gnu --no-run` 後、生成exeをWindowsで直接実行（`closing_during_export`）：4件成功。
- `cargo clippy --locked -p nene-ledger-application -p nene-ledger --all-targets -- -D warnings`、`cargo clippy --locked -p nene-ledger --target x86_64-pc-windows-gnu --all-targets -- -D warnings`、整形・規約検査（497ファイル）：成功。
- X11（Xvfb）：100万行を含むUTF-8の原本の1セルを変更し、書き出し中に閉じるボタン→保存を選択。選択後にも書き出し先が未作成・原本未変更であることを確認。書き出し→原本保存→窓終了の後、両ファイルが編集を含み、残る行のバイトが保たれることを確認。性能測定ではない。
- 読み取り専用の独立レビューで追加指摘なし。原本の保存開始は既存の外部変更検査を通る。

Windowsの画面は今回未確認。依存・スキーマ・`#[expect]`追加なし。成功済みの検証は実装が変わらないPR・統合時に再利用する。

---

## 114. 表示上限を超える行の全体を構造検査する（GitHub Issue #568・ADR 0038）

2026-12-02。VALD-01 / FR-003 / FR-023 / BIG-04 / ARC-001 / QLT-008 / QLT-013。

- `RecordStarts::step_observed` は索引と同じ状態遷移を観測し、列数と引用符の後続文字を数える。復号は既存の文字コード表のDecoderを使い、4 KiBの出力を捨てながら不正バイトだけを覚える。全体の文字列・フィールド配列は作らない。
- 完成索引の長い行を64 KiBずつ読み、`WindowRecord` に固定量の `StructureSummary` だけを添える。表示・raw編集・通常検索の読み取り上限は変えない。件数と構造検索は同じ要約で判定し、索引未完了は未検査のまま。
- 境界探索の塊（最大1 MiB）と全文検査の塊の前で中止を受ける。途中の中止・短縮読み取りは部分要約を公開しない。

| 対象 | 実行・結果 |
| --- | --- |
| 参照実装との一致 | `cargo test --locked -p nene-ledger-scan structure_`：4件成功（新規3件と既存1件）。6文字コード・4引用方法・2方針、塊1/2/3/7/64、300種類の生成入力で `Records` と要約が一致。実ファイルの途中短縮で失敗し、部分要約を持たないことも確認 |
| 長い行と移動 | app `long_structure`：4件成功後、境界探索中の中止を1件追加して対象1件成功。計5件で、1 MiBより後ろの列数差・不正バイト・後続文字、末尾の閉じない引用符、件数と前後移動、UTF-16 Literal・Shift_JISの2バイト目、検査中と境界探索中の中止を確認 |
| 既存の読み取り境界 | `cargo test --locked -p nene-ledger-scan record_starts::tests`：8件、`--test folding`：10件、`--test reading`：21件、`--test encoding`：9件成功。状態機械と範囲読み取りを変更したため、索引・表示上限・通常の畳み込み・文字コードの境界を確認 |
| Windows上の単体テスト | `cargo test --locked --target x86_64-pc-windows-gnu -p nene-ledger -p nene-ledger-scan --no-run` 後、生成exeをWindowsで実行。scan `structure_`：4件、app `long_structure`：5件成功。未実行のbackgroundテストexeのリンク時に`.drectve`警告あり。対象exeの生成・実行は成功 |
| 静的検査 | core・scan・appのLinux向けall-targets clippy、scan・appのWindows向けall-targets clippy（各`--locked`・`-D warnings`）、規約検査503ファイル：成功 |
| X11（Xvfb） | 正常20行と長い3行のBOM付きUTF-8。列数差2・閉じない引用符1・不正バイト1・引用符後続1を一覧表示。不正バイトの行へ移動、F8 / Shift+F8の周回、原本バイト不変を確認。表示は1 MiBで切り詰めたまま |
| 独立レビュー | 読み取り専用。参照経路・未完成索引・最終MoreThan・中止/失敗・通常経路への影響を確認し、追加指摘なし |

Windowsの画面は今回未確認。既存の切り詰め表示が部分のセル数を全体の列数差として示す問題は #569 へ分離。依存・スキーマ・`#[expect]`追加なし。成功済みの検証は実装が変わらないPR・統合時に再利用する。

---

## 115. 切り詰めた行の部分的な列数を断定しない（GitHub Issue #569）

2026-12-02。FR-003 / FR-005 / FR-023 / KEEP-05 / ADR 0026。

既存の `CutRecord` を表の描画へ渡し、切り詰めた行の列数を不明として扱う。行番号の列数差の注意色・帯を付けず、未読の先を欠損セルとして描かない。詳細ペインは部分の列数差を出さず、未読セルも切り詰め中と示す。余計なセルの除去は `Notice::EditCut` で拒否する。

- `cargo test --locked -p nene-ledger-application truncated_row_`：2件成功。修正前は列数差の誤表示とセル削除による差分発生の両方が失敗。切り詰め情報を解除すると通常の欠損・列数差の表示へ戻ることも確認。
- application `a_cut_row_says_so`：1件、`extra_cells`：2件成功。既存の切り詰め表示・再読込・通常行のセル除去とUndo・保存計画を確認。
- `cargo test --locked -p nene-ledger-application --target x86_64-pc-windows-gnu --no-run` 後、生成exeの `truncated_row_` をWindowsで直接実行：2件成功。
- `cargo clippy --locked -p nene-ledger-application --all-targets -- -D warnings`、規約検査503ファイル：成功。
- X11（Xvfb）：第114節と同じ長い行を含む原本で、誤った注意色・欠損模様・「1列なので不一致」の文言が消え、切り詰めの表示が残ることを確認。一覧・種類別移動・周回と原本バイト不変も維持。
- 読み取り専用の独立レビューで追加指摘なし。

Windowsの画面は今回未確認。切り詰めた行を含む範囲集計の完全性は #571 へ分離。依存・スキーマ・`#[expect]`追加なし。成功済みの検証は実装が変わらないPR・統合時に再利用する。

---

## 116. 切り詰めた行の部分集計を完全な結果として出さない（GitHub Issue #571）

2026-12-03。FR-003 / FR-005 / FR-026 / VIEW-14 / QLT-001 / QLT-013。

画面内・範囲の再読込・バックグラウンドの各経路で、選択した本文に切り詰めた行があれば `SelectionTotals::Truncated` として件数・合計・平均を出さず、理由を表示する。`CutRecord` の後着時と切り詰め状態の解除時は集計キャッシュを破棄する。見出しと選択範囲外の行は対象外。`TotalsFold` は該当行で完了し、部分の `SelectionStats` を返さない。

- `cargo test --locked -p nene-ledger-application totals`：9件成功。追加2件は表示済み集計への切り詰め情報後着・正常復帰と再読込経路の拒否・見出し/選択外除外。後着時の回帰テストは修正前に失敗した。
- application `a_range_outside_the_visible_rows` と `a_range_over_the_row_limit`：各1件成功。通常の再読込集計とバックグラウンド要求・中止を維持。
- `cargo test --locked -p nene-ledger totals_fold`：4件成功。1 MiB超の行を実際に読み、畳み込みの結果が部分集計を返さないこと、見出し・選択外の長い行は妨げないことを確認。
- `cargo test --locked -p nene-ledger -p nene-ledger-application --target x86_64-pc-windows-gnu --no-run` 後、生成exeをWindowsで直接実行：app `totals_fold` 4件、application `truncated_totals` 2件成功。
- `cargo clippy --locked -p nene-ledger -p nene-ledger-application --all-targets -- -D warnings` と同じ対象の `--target x86_64-pc-windows-gnu`：成功。規約検査503ファイル、整形、差分空白検査：成功。
- X11（Xvfb）：通常の2行で件数2、長い行を選ぶと「長い行の全体を読めないため、合計を出せません」、通常の範囲へ戻ると件数2に復帰。原本バイト不変。
- 読み取り専用の独立レビューで追加指摘なし。

長い行そのものの数値集計は行わず、集計不能として明示する。Windowsの画面は今回未確認。依存・保存スキーマ・`#[expect]`追加なし。成功済みの検証は実装が変わらないPR・統合時に再利用する。

---

## 117. 長い見出しの部分列数を比較基準にしない（GitHub Issue #574）

2026-12-03。FR-003 / FR-005 / FR-023 / FR-026 / ADR 0026 / ADR 0038。

比較基準にする見出しの `CutRecord` を本文の窓とは別に保持し、切り詰めた見出しの列数を `expected_columns` から返さない。表・詳細・余剰セル除去・範囲集計・F8の共通基準を止める。構造検査は列数を未比較と記録し、引用符・不正バイト・引用符の後続文字は引き続き調べる。一覧は「検査は一部のみ · 見出しの列数が不明で未比較」と示す。

- application `truncated_header_is_not_a_column_count_reference_after_scrolling`：修正前は `Some(2)` を返して失敗、修正後成功。スクロール後も不明を保持し、余剰セル除去が差分を作らず、F8が比較不能を示す。
- `cargo test --locked -p nene-ledger-application header`：44件、`structure_`：8件、`replace_guide`：1件、`the_next_ragged_row_is_searched_like_a_find`：1件成功。見出し変更・保存・複数行・通常比較・部分検査表示を確認。
- `cargo test --locked -p nene-ledger structure_fold`：4件成功。見出しありの比較不能と見出しなしを区別し、列数差を数えず引用符の後続文字を検出。列数未比較と未読行が併存する表示も追加確認。
- Windows向け生成exeを直接実行：app `structure_fold` 4件とapplication `truncated_header` 1件成功。追加した併存表示もapp `truncated_header` 1件で成功。
- application / appの `cargo clippy --locked --all-targets` はLinux・Windows向けとも成功。規約検査503ファイル、整形・差分空白検査成功。
- X11：3列の長い見出しと正常3列の本文30行で再現。修正前の「見出し2列」「構造の問題30件」と赤い行番号が消え、部分検査の理由を表示。末尾へ移動した後も誤判定せずF8は比較不能、原本バイト不変。
- 読み取り専用レビューで本差分への指摘なし。別の既存不具合（スクロール後の長い固定見出しの編集入口）は #575 へ記録。

長い見出しの列数比較は保留する。Windows画面は今回未確認。依存・保存スキーマ・`#[expect]`追加なし。成功結果は実装が変わらないPR・統合で再利用する。

---

## 118. 固定した長い見出しの編集拒否をスクロール後も保つ（GitHub Issue #575）

2026-12-03。FR-003 / FR-005 / EDIT-04 / ADR 0026 / ADR 0034。

切り詰めた固定見出しの全行を原本の行IDで保持する。読んだ位置を行IDへ戻して記録し、`open_editor` は表示窓の切り詰め情報に加えて固定見出しも確認する。保存時は見出しと同じ新しい原本番号へ移す。最初の見出しを切り詰めた場合だけ列数比較を止める既存の扱いも維持する。

- `cargo test --locked -p nene-ledger-application cut_header_editing`：2件成功。両方とも修正前は編集を許可して失敗。単一見出しのスクロール前後、2行見出しの各行、前書き追加/削除、保存後の保護、正常な別の見出しの編集を確認。
- application `renam`：8件、`truncated_header`：1件成功。名前変更・Undo・保存・Tab・取消、部分列数を基準にしない扱いを維持。
- Windows向けapplicationテストexeを直接実行：`cut_header_editing` 2件成功。
- `cargo clippy --locked -p nene-ledger-application --all-targets -- -D warnings` とWindows向け同対象：成功。規約検査503ファイル、整形・差分空白検査成功。
- X11：1 MiB超の固定見出しがある表を末尾へ移動し、見出しのダブルクリックで編集を試みた。編集欄は開かず「1 MiBで切り詰めた行のセルは直せません」と表示、原本バイト不変。
- 読み取り専用レビューで追加指摘なし。

Windows画面は今回未確認。依存・保存スキーマ・`#[expect]`追加なし。成功結果は実装が変わらないPR・統合で再利用する。

---

## 119. F8の結果案内を長い行の全体検査と揃える（GitHub Issue #578）

2026-12-03。FR-023 / ADR 0038。`FindNotice::NoRagged` の状態行と検索案内から、#568より前の「長い行は検査対象外」を削除し「該当する行は見つかりませんでした」に揃えた。未検査の説明は構造検査一覧の既存の部分検査表示を使う。

applicationの `the_next_ragged_row_is_searched_like_a_find` と `find_and_replace_guides_fit_the_narrowest_palette` が各1件成功。対象クレートの全target clippy、規約503ファイル、整形・差分空白検査成功。文言のみで検査の実装は不変のため、第114・117節の構造検査結果を再利用し、OS別の検査は再実行していない。依存・スキーマ・`#[expect]`追加なし。

---

## 120. F5の再読込経路を同じ読み方の新規読込と照合する（GitHub Issue #580）

2026-12-03。FR-003 / FR-019 / QLT-008 / QLT-013 / ADR 0039。

製品コードを変えず、F5が使う `Reader::reopen_saved`・`read_trial`・`rebuilt` を、同じ読み方で別のReaderから開いた表と比較するテストを追加した。画面上のカーソル位置とF5の二段階確認は別途X11で確認した。

- `cargo test --locked -p nene-ledger reload_`：4件成功。短縮された原本の新しい値・索引と古い編集の破棄、複数行見出し、切り詰めた見出しから通常見出しへの状態更新と編集再開、開き直せない際の旧原本・道筋・印の保持を確認。
- Windows向けテストexeの `reload_` を直接実行：4件成功。置換はLinuxの `RenameReplacing` とWindowsの `FileReplacing` を使用。テスト専用ファイルはOSの一時ディレクトリに作り、正規化した道筋を渡す。
- 初期のWindows試験は単純なrenameが開いたファイルの置換を拒否し、置換ポートへ変更後も相対ルートの道筋で失敗した。OS固有の一時ディレクトリと正規化した道筋に修正して成功。製品の再読込処理を変更したものではない。
- appの全target clippyはLinux・Windows向けとも成功。規約503ファイル、整形・差分空白検査成功。
- X11：1000行の原本を外部から2行へ置換してF5。新しい値と2行表示になり、末尾のカーソルは新しい末尾へ収まった。編集後の外部置換では最初のF5が編集を残して確認を表示し、次のF5で新しい値へ切り替わった。外部で置いた原本のバイトは不変。

#552の別名保存・救出方針は回答待ちのまま。Windows画面は今回未確認。依存・保存スキーマ・`#[expect]`追加なし。成功結果はテスト内容が変わらないPR・統合で再利用する。

---

## 121. 病的な正規表現の終了を限定したrelease計測で記録する（GitHub Issue #582）

2026-12-03。SEC-04 / QLT-001 / QLT-008 / QLT-014 / ADR 0030・0031。

`python3 tools/bench-pathological-regex.py` は、既存coreテスト `find_query::tests::pathological_patterns_finish_on_long_cells` をreleaseで組み立て、ウォームアップ1回と測定5回だけ実行する。各回が1件成功することを確認し、1回30秒を超えれば失敗する。ビルド時間は測定しない。実測は43.715〜55.441 ms、中央値45.423 ms（テストプロセス全体）。条件・入力・解釈の限界は [benchmarks第22節](benchmarks.md#22-病的な正規表現の既存回帰テストgithub-issue-5822026-12-03sec-04)。

道具の実行・規約検査503ファイル・差分空白検査成功。製品とテストの実装は不変で、全件・Windowsの再検証は行っていない。依存・スキーマ・`#[expect]`追加なし。1GB全体の比較相手との測定とWindowsの実測は本件で完了扱いにしない。

---

## 122. 編集行の未編集セルを生バイトで照合（GitHub Issue #584・KEEP-03・ADR 0024）

2026-12-03。製品コードは変更せず、保存計画の既存無作為テストを補強した。

- `random_edits_change_only_the_edited_cells` は従来の値・改行・未編集行全体に加え、編集行でも未編集セルの `Field::raw` を原本と出力で比較する。引用符・エスケープも比較対象になる。
- 共通の入力候補に引用された `a` と引用された空文字を追加し、同じ値の引用なし表現と区別する。セル編集2,000例・行の足し消し2,000例・列の足し消し1,000例はそれぞれ固定種。列の試験の既存の値比較を、生バイト比較済みとは扱わない。
- `cargo test --locked -p nene-ledger-application save_planning::tests::random_`：3件成功。
- Windows向けに `cargo test --locked -p nene-ledger-application --target x86_64-pc-windows-gnu --no-run` で作ったexeの同じフィルター：3件成功。WindowsのGUI確認ではない。
- application全target clippy・整形・規約検査・差分の空白検査：成功。抑制追加なし。
- ADR 0024の既存検証は第110節の `save_planning::tests` 18件・`edit_history::tests` 4件の成功を再利用。該当する無変更保存・固定入力の保全・Undo/Redo実装とテスト本体は不変。M2全体の完了を意味しない。

## 123. 保存クレートの書込みAPIを担当ファイルに限定（GitHub Issue #586・CNF-015・ADR 0025）

2026-12-03。製品コードは変更せず、xtaskの既存字句検査を `store/src/` に広げた。

- scanの既存拒否を維持し、`.create_new(true` も検出する。storeでは一時ファイル生成・保存の片付けと属性・保存先へのrenameを、既存の担当ファイルとAPIの組合せだけに許可する。
- `cargo test --locked -p xtask cnf015`：5件成功。scanの拒否と読込、storeの直接書込み24通り、許可APIの担当内外、テストモジュールと結合テストの除外を確認。
- 実ファイルの発火確認：`temporary_file.rs` に `File::create`、`save_job.rs` に `fs::write` を本番コードとして一時挿入した各回で、`make conformance`と同じxtask入口がCNF-015を1件報告し失敗。両ファイルを元のバイトへ戻した後、`make conformance` は503ファイルで成功。
- `cargo clippy --locked -p xtask --all-targets -- -D warnings`・整形・差分空白検査は成功。製品テストは製品コードが不変なので再実行しない。抑制追加なし。
- 読み取り専用の独立レビュー：scanの既存検出の維持、storeのAPI別例外、同じ行の別禁止APIの検出を確認し、追加指摘なし。
- 限界：別名・間接呼び出し・引数の道筋・許可ファイル内で原本を渡す誤りは証明しない。原本保全の全体をこのゲートだけで保証したとは扱わない。


## 124. 保持した古い原本からだけ別名保存する（GitHub Issue #552・FILE-01・ADR 0039）

2026-12-03。施主が「古い原本が読める場合だけ別名保存」を受理。失われた原本の救出方式は別途扱う。

- `Source::metadata` が開いたままの口の情報を返し、storeの `stamp_of_metadata` がパスと同じ規則で印にする。別名保存は計画の前と置換直前に保持原本の印を比べる。外部変更後の元の保存先は拒み、形式を変える書き出しのパス監視は維持する。
- 既存の `ClosePrompt` を再利用。古い原本が使えれば別名保存／捨てて読み直す／取消、使えなければ後二つだけでEnterは取消。確定前の入力も保護し、明示した破棄はF5と同じ読込経路へ渡す。閉じる前の保存も救出可能なら別名へ進む。
- 元の行を確定した後の再読込要求は、外部変更中には返さず保持する。SaveAs取消後も古い索引で読まず、原本の復帰後に再開する。

| 検証 | 結果 |
| --- | --- |
| app `saving::tests::rescue_` | Linux・Windowsで4件成功。外部置換後の編集保存と外部変更の保全、原本と同じ保存先の拒否、原本削除後の別名保存、その場の書換えと保存中変更の拒否 |
| application `outside_rescue` | Linux・Windowsで6件成功。確認・取消・未確定入力・SaveAs・明示破棄・閉じる・元の行の再読込保留。最後の再読込保留は修正前失敗→修正後成功 |
| Windowsの名前比較 | 削除済み原本の `removed.csv` / `REMOVED.CSV` は修正前に拒否漏れを再現し、修正後成功。adapters-windows `path_names::tests` 1件も成功（ASCII・アクセント付き文字） |
| 既存の直接境界 | application `close_prompt` 既存3件・`closing_` 7件・`reloading_over_edits` 1件・`raw_record_root_commands` 1件成功。store `locating::tests::two_spellings` 1件成功。app `unrepresentable_cells_and_the_same_file` は両OSで1件成功 |
| X11（Xvfb） | 未確定セル→外部置換→救出確認→取消→Ctrl+Shift+Sで保存。外部変更のバイト不変、引用符を含む救出結果一致。救出先をその場で書換えた場合は別名保存が出ず、Enter取消で入力保持、明示破棄で読み直す |
| 書き出しとの境界 | 未保存編集→Shift_JIS往復警告待ち→外部置換→再アクティブ化→救出確認取消→別名保存成功をX11で操作。取り消した書き出し先は未生成、原本と救出先をバイト照合 |
| 規約 | 変更したクレートの全target clippyはLinux・Windows向けで成功。整形・規約506ファイル・差分空白検査成功 |
| 独立レビュー | 読み取り専用。往復警告待ちの状態残留とWindowsの不存在名の大小文字判定を指摘・修正して再確認。元の行の再読込保留も追加指摘なし |

WindowsのexeはWindows上で直接実行した。Windows画面・IMEの確認ではない。X11は隔離した表示で、既存の原本や利用者の窓を操作していない。

依存：既存Windows依存へ `Win32_Globalization` 機能を追加。前後の `cargo tree --locked -p nene-ledger-adapters-windows --target x86_64-pc-windows-gnu --prefix none` は一致し、クレート・Cargo.lock・許可ライセンスは不変（deny.tomlに記録）。`path_names::same_name` のOS呼出しに `#[expect(unsafe_code, reason = "RS-010: …")]` を1件追加。保存スキーマの変更なし。

限界：原本の検出は従来どおり大きさ・更新日時・取得できる同一性で、内容のハッシュではない。古い原本を失ったときの編集救出は未実装。Windowsの名前比較が失敗した場合、大小文字だけが異なる名前はcase-sensitiveフォルダでも保守的に拒む。

## 125. 列変更後も未編集セルの生バイトを照合（GitHub Issue #589・KEEP-03・ADR 0027）

2026-12-03。第122節で値だけを比較していた列の試験を補強した。製品コードは変更していない。

- `random_column_changes_rebuild_rows_with_the_same_values` の固定種1,000例で、残した原本列の未編集セルについて `Field::raw` を比較する。引用符とエスケープを含み、追加列・編集済みセル・原本にないセルは既存の値比較で検証する。
- 構造変更後に空セル1つとなる行だけは、ADR 0024の決定4とADR 0027の決定5に従い出力 `""` を期待する。比較から除外せず、この正規化も検証する。
- `cargo test --locked -p nene-ledger-application save_planning::tests::random_column_changes_rebuild_rows_with_the_same_values -- --exact`：1件成功。
- Windows向け `cargo test --locked -p nene-ledger-application --target x86_64-pc-windows-gnu --no-run` で作ったexeの同じ完全名を `--exact` で実行：1件成功。Windows GUIの確認ではない。
- applicationのLinux・Windows全target clippy、整形、規約検査、差分の空白検査：成功。依存・スキーマ・抑制追加なし。
- 生バイト比較を同じ意味の再エンコード比較へ弱めていない。第122節のセル編集・行操作の結果は、該当実装とテストが不変のため再利用する。

## 126. Windowsの救出操作と保存開始失敗の確認（GitHub Issue #591・#592・FILE-01・ADR 0039）

2026-12-03。第124節の救出をWindowsのexeから操作し、保存開始の失敗で確認へ進まない穴を修正した。

- #591：未保存編集のある原本を外部置換し、再アクティブ化で「別名で保存／捨てて読み直す／やめる」を表示。取消後のCtrl+Shift+SでOSの保存先ダイアログへ進み、救出先の編集値・引用符をバイト照合した。外部置換した原本は不変。
- 救出先で未確定入力を持つ間に原本をその場で書き換えると、「捨てて読み直す／やめる」だけを表示。Enterは取消で入力を保持し、Ctrl+Shift+Sは保存へ進まない。Ctrl+Sで問い直してDを選ぶと新しい原本を読み直す。元の外部変更のバイトは不変。
- #592：窓が前面のまま外部置換した後のCtrl+Sでは、開始時の失敗が確認へ接続されていなかった。`Viewer::start_saving`・`start_saving_as`の失敗も、既存の`check_outside`へ接続した。実行中の保存失敗と同じ経路を使う。
- `cargo test --locked -p nene-ledger start_failure_opens_outside_question_without_activation`：修正前2件失敗（確認が出ない）、修正後2件成功。通常保存・元の原本名への別名保存の開始失敗で、原本を保護し編集を残して確認を出す。
- `cargo test --locked -p nene-ledger --target x86_64-pc-windows-gnu --no-run`で作ったexeの同じフィルター：2件成功。
- 修正後のWindows画面で、外部置換後のCtrl+Sだけで確認を表示（最小化や再アクティブ化は不要）。EnterからOSの別名保存へ進め、救出先の全バイトと原本不変を確認した。
- appのLinux・Windows全target clippy、整形、規約検査506ファイル、差分の空白検査：成功。Windows GUI用ビルドは成功したが既存の`corrupt .drectve at end of def file`リンク警告1件を出した。
- 保存の本体・確認画面の状態遷移は不変。第124節の対象検証を再利用。依存・スキーマ・`#[expect]`追加なし。IME・倍率別の見え・人が触る手応えは未確認で、M2完了を意味しない。

## 127. Windowsの長い1行文字列を折り返さず描く（GitHub Issue #598・#599）

2026-12-03。QLT-013・ARC-001・ARC-011・RS-010・VALD-01・EDIT-04。

- #598のWindows画面で、1 MiBの表示上限より後ろの不正バイト・引用符後の文字を含む長い行を検査。列数2件・未閉鎖1件・不正バイト1件・引用符後1件を一覧し、不正バイトの23行目へ移動、F8で同じ種類を周回した。原本は全バイト不変。
- 長い見出しと正常本文30行では、列数違い30件を誤って出さず「見出しの列数が不明で未比較」と表示。末尾へ移動後のF8も比較不能を示した。
- この見出しの列を選ぶだけで詳細ペイン以降・タイトルの描画が欠けたため#599で修正。Windowsの文字配置幅100,000に対する既定折り返しで複数行となり、1行分の`GetLineMetrics`バッファが不足してフレーム後半を中断していた。
- `Pen::format`で`DWRITE_WORD_WRAPPING_NO_WRAP`を明示。配置はapplication、UIの描画命令は1行という既存契約を保つ。描画・文字幅・強調範囲は同じ書式経路を使い、既存のクリップを維持する。
- 公式の[GetLineMetrics](https://learn.microsoft.com/en-us/windows/win32/api/dwrite/nf-dwrite-idwritetextlayout-getlinemetrics)のバッファ条件と、[NO_WRAP](https://learn.microsoft.com/en-us/windows/win32/api/dwrite/ne-dwrite-dwrite_word_wrapping)の配置幅を越えても同じ行に保つ規則に照合した。
- `cargo test --locked -p nene-ledger-ui-win32 --target x86_64-pc-windows-gnu --no-run`で作ったexeの`pen::tests::`：1,048,576字の列名と空白を含む長い名札の2件は、修正前にHRESULT `0x8007007A`で失敗、修正後2件成功。実際のDirectWriteで製品と共通の書式・配置・計測を通す。
- 修正後のWindows画面で長い見出しの列を選んでも全体が描かれ、末尾へ移動して見出しをダブルクリックすると「1 MiBで切り詰めた行のセルは直せません」を表示した。原本は全バイト不変。
- Windows向けui-win32全target clippy、整形、規約検査506ファイル、差分の空白検査は成功。Windows exeとテストexeのビルドは成功したが、既存の`.drectve`リンク警告が出た。読み取り専用レビューで追加の指摘なし。
- 依存・スキーマ変更なし。既存unsafe抑制の理由をAPI追加に合わせ、テスト用DirectWrite工場の生成に理由とSAFETY付き`#[expect(unsafe_code)]`を1件追加。保存・編集保護は不変。改行入りの見出しを読み込んだ追加見本も、表・詳細ペインの両方で既存の改行記号を表示して正常描画した。IME・倍率・施主の手応えは未確認。

## 7. active の規則と、その証明

CNF-009 は active の規則ごとに `| ID |` で始まる行がここにあることを要求する。

| 規則 | 最小の違反 | 検証経路 | 実測 |
| --- | --- | --- | --- |
| RS-001 | 非公開 newtype をモジュール外で直接構築 | `make prove` P-15 | E0603 |
| RS-002 | `match` に `_`・variant の漏れ | P-04 / P-05 | `wildcard_enum_match_arm` / E0004 |
| RS-003 | 未初期化・部分構築・`Default` | P-16 / P-17 ＋ CNF-001 | E0381 / E0063 / xtask |
| RS-004 | `unwrap` | P-13 | `unwrap_used`（forbid） |
| RS-005 | `unwrap`・slice の添字 | P-13 / P-14 | `unwrap_used` / `indexing_slicing` |
| RS-006 | `dyn Any` | CNF-002 の反例テスト | xtask |
| RS-007 | `as` で数値変換 | P-06 | `as_conversions` |
| RS-008 | 未文書の公開関数 | P-09 | `missing_docs` |
| RS-009 | `OnceLock` | P-18 ＋ CNF-002 | `unsafe_code` / xtask |
| RS-010 | `unsafe` ブロック・`build.rs` | P-18 ＋ CNF-002 / CNF-008 / CNF-014 | `unsafe_code` / xtask |
| RS-011 | 認知的複雑度 13・62 行の関数 | P-11 / P-12 | `cognitive_complexity` / `too_many_lines` |
| RS-012 | `mod.rs`・2 つ目の主要宣言 | P-10 ＋ CNF-003 | `mod_module_files` / xtask |
| RS-013 | 束縛名 `data`・型名の語尾 `Manager` | P-26 ＋ CNF-004 | `disallowed-names` / xtask |
| RS-014 | `println!` | P-19 | `print_stdout` |
| RS-015 | core の `std::time`・ui の `std::env` | CNF-012 の反例テスト | xtask |
| RS-016 | `HashMap` | P-07 | `disallowed-types` |
| RS-017 | release で `255_u8 + 1_u8` | P-21 | `attempt to add with overflow`・終了 101 |
| RS-018 | 型注釈の無いリテラル | P-08 | `default_numeric_fallback` |
| RS-019 | forbid を `#[expect]`・腐った `#[expect]`・`#[allow]` | P-01 / P-02 / P-03 ＋ CNF-006 | E0453 / unfulfilled / `allow_attributes` |
| ARC-003 | core の `#![no_std]` を外す・core で `std::time`・core に `regex` | CNF-007 / CNF-012 / CNF-013（実ファイル・第 8 節）＋ `cargo check` | xtask / E0433 |
| QLT-009 | 閾値を実測より上に置く | `make coverage`（第 8 節） | cargo-llvm-cov・終了 1 |
| ARC-002 | クレートの循環・xtask に依存を足す | P-23 ＋ CNF-013（実ファイル・第 5 節） | `cyclic package dependency` / xtask |
| ARC-007 | アダプタ・scan・store の外で `std::time` | CNF-012 の反例テスト | xtask |
| ARC-013 | 許可外のライセンス・先回りの許可・lock 無し・xtask の依存 | P-24 / P-25 / P-22 ＋ CNF-013（実ファイル・第 5 節） | cargo-deny / `--locked` / xtask |
| QLT-002 | 警告・整形・rustdoc | P-01〜P-20・`make doc-check` | clippy / rustfmt / rustdoc |
| QLT-003 | `#[allow]`・設定での `allow` | P-03 ＋ CNF-011（実ファイル・第 5 節） | `allow_attributes` / xtask |
| QLT-004 | 整形の差分 | P-20 ＋ CNF-011 | `cargo fmt --check` |
| QLT-011 | lock の無い状態で `--locked` | P-22 | `cannot create the lock file` |
| CNF-001 | `#[derive(Default)]` ほか | `cargo test -p xtask` の正例・反例 | xtask |
| CNF-002 | `dyn Any`・`OnceLock` ほか | 同上 | xtask |
| CNF-003 | 2 つ目の主要宣言 | 同上 | xtask |
| CNF-004 | 型名の語尾・モジュール名 | 同上 | xtask |
| CNF-006 | 規則 ID の無い `reason` | 同上 | xtask |
| CNF-007 | `-core` の `lib.rs` に `#![no_std]` が無い | 同上 | xtask |
| CNF-008 | `build.rs` | 同上 | xtask |
| CNF-009 | 本文とマトリクスの不一致・証明行の欠落 | 同上 ＋ 実ファイル（第 5 節） | xtask |
| CNF-010 | Issue 番号の無いタスクの印 | 同上 ＋ 実ファイル（第 5 節） | xtask |
| CNF-011 | 設定での `allow` | 同上 ＋ 実ファイル（第 5 節） | xtask |
| CNF-012 | 中核と UI の `std::time` / `std::env` | 同上 | xtask |
| CNF-013 | 許されない依存 | 同上 ＋ 実ファイル（第 5 節） | xtask |
| CNF-014 | unsafe を許すクレートの lint の表のずれ | 同上 | xtask |
| CNF-015 | scan の書込み・store の直接書込みと担当外API | 単体テスト ＋ 実ファイル（第123節） | xtask |
| CNF-016 | どのクレートでも `std::net`・`new_window` の外の `Command`・`Win32_Networking` | 同上 ＋ 実ファイル（第 95 節） | xtask |
| GIT-001 | `Closes #N` の無い PR 本文 | 単体テスト ＋ CI の `make ci`（第 51 節） | xtask |
| GIT-002 | 形の違う枝名・`main` への直接 push | `validate-git`（第 6 節）＋ ruleset（第 51 節） | xtask / GitHub |
| GIT-003 | 形の違う件名・PR タイトル | commit-msg フック（第 6 節）＋ CI（第 51 節・実行 41832778822 が失敗） | xtask |
| GIT-004 | 欄の無い PR 本文・squash 以外のマージ | 単体テスト ＋ CI（第 51 節）＋ ruleset（第 51 節） | xtask / GitHub |
| GIT-005 | 管理するファイル・コミット・PR 本文の絶対パス | `validate-git`（第 6 節・第 51 節） | xtask |
| QLT-005 | CI 側にだけある検査 | `check.yml` は `make ci` だけを呼ぶ。手元と同じ出力（第 51 節） | GitHub Actions |
| QLT-012 | draft の PR で必須 check が走る・欄の無い本文 | 単体テスト（`pull_request_rejects_draft_missing_close_and_bad_title`）＋ `check.yml` の `if: draft == false` | xtask / GitHub Actions |

## 128. 書き出し失敗から外部変更の保護へ進む（GitHub Issue #619・FILE-01・ADR 0039）

2026-12-03。窓が前面のまま原本が外部変更され、書き出しを断った場合、書込みは止まるが画面が古い索引の操作を受け続けていた。`Viewer::export_failed` から通常保存と同じ `check_outside` を呼び、未保存編集と保持原本の状態に応じた既存の選択画面へ進める。開始時と裏の仕事の失敗はこの共通経路を通る。

- `cargo test --locked -p nene-ledger viewer::tests::export_failure_`：修正前2件とも外部変更の選択画面が出ず失敗、修正後2件成功。
- 同じ2件を `cargo test --locked -p nene-ledger --target x86_64-pc-windows-gnu --no-run --message-format=json` で作ったテストexeから、Windows上で `viewer::tests::export_failure_` を指定して実行し、2件成功。
- 開始失敗のテストは原本を外部置換して実際の書き出し開始経路を通す。原本と既存出力のバイト不変、未保存編集保持、既定の選択が別名保存であることを確認。
- 失敗通知共通経路のテストは保持原本をその場で変更し、書き出し中の状態から `ChangedOutside` を渡す。救出を勧めず、既定の取消で編集を保持する。実時間のスレッド競合やWindows画面操作を再現したものではない。
- appのLinux・Windows全target clippy（`--locked -p nene-ledger --all-targets`、Windowsは `--target x86_64-pc-windows-gnu`、`-- -D warnings`）、`cargo fmt --all -- --check`、`make conformance`、`git diff --check` 成功。
- 観測・保護・保存の実装経路は既存のまま。依存・設定形式・`#[expect]`追加なし。IME・倍率・施主の手応えは未確認。

## 129. 境目走査のinline指定後も参照実装と同じ切り方を保つ（GitHub Issue #627・QLT-008・QLT-013・ADR 0006）

2026-12-03。`RecordStarts` の `step`・`step_observed`・`advance` に通常の `#[inline]` を付けた。状態遷移・観測の呼出し順・文字の単位・読込量は変えていない。性能の採用判断と測定条件は [benchmarks 第28節](benchmarks.md) に記録する。

- `cargo test --locked -p nene-ledger-scan --lib record_starts::` 8件、`--lib index_builder::` 10件、`--lib structure_stream_tests::` 2件成功。UTF-16・Shift_JIS・引用符・改行・塊境界を参照実装と照合。
- `cargo test --locked -p nene-ledger-scan --test reading --test folding --test encoding`：21＋10＋9件成功。長い行・未完成索引・範囲の読み直し・Literal・分割仕事・中断を含む。
- 上記6群を `cargo test --no-run --locked -p nene-ledger-scan --lib --test reading --test folding --test encoding --target x86_64-pc-windows-gnu --message-format=json` で構築し、Windows上で同じフィルタを指定。計60件成功。テスト専用の一時ドライブで見本を書き、終了後に割当てを解除した。
- scanのLinux・Windows全target clippy（`cargo clippy --locked -p nene-ledger-scan --all-targets`、Windowsは `--target x86_64-pc-windows-gnu`、末尾 `-- -D warnings`）、`cargo fmt --all -- --check`、`make conformance`（506ファイル）、Windows release製品ビルド成功。
- Windowsの最初の実行補助はスクリプトのパス形式が誤り、テストを開始できなかった。形式を直した後の6群すべての成功を採用し、終了コードだけで成功とは判定していない。
- 新しい依存・設定形式・`unsafe`・`#[expect]`追加なし。既存の参照照合を使い、属性の有無だけを検査するテストは追加していない。GUI操作・IME・倍率・一般の入力での性能保証は今回の対象外。

## 130. 検索の除外を分割前へ移しても行番号と読み方を保つ（GitHub Issue #629・QLT-008・QLT-013・ADR 0006/0030/0033）

2026-12-03。既存の `FindFold` の除外条件を `RecordFold::skips_record` に共用し、全体を読めた短い行だけ、既存 `windowing` 経路でセル分割・所有コピーより前に判断する。行の境目とセル分割は同じ実装を使う。除外した行も `FoldChunk::advance` で番号・進捗・次の目印へ数える。長い行は `read_one`、構造検査は早期除外なし、通常の読出しは従来の分割を通る。

- `cargo test --locked -p nene-ledger-scan --test folding skipped_records_`：接続前は2件失敗、接続後は2件成功。索引あり・なし、範囲途中、塊の大きさ、全行除外、早期一致・中断を確認。
- `cargo test --locked -p nene-ledger-scan --test reading --test folding --test encoding`：21＋12＋9件成功。その後追加した `--test folding skipped_short_records_` 1件成功。短い除外行→長い引用行／Literalで読む行→短い行の混在を複数の塊サイズで確認した。既存の長い行・未完成索引・参照照合・分割仕事も成功。
- `cargo test --locked -p nene-ledger find_fold::tests::` 6件、`structure_tests::` 10件成功。新しい `early_prefilter_keeps_edits_unicode_column_order_and_bounds` は、原本で不一致でも未保存編集にある一致、UTF-16、全角文字、正規表現、列順、削除行、見出し、前後検索を確認。
- 上記のscan3群とapp2群をWindows targetで `cargo test --no-run --locked --target x86_64-pc-windows-gnu --message-format=json` で作り、Windows上で同じフィルタを指定して実行。21＋13＋9＋6＋10＝59件成功。Linuxも合計59件。テスト専用ドライブの割当ては終了後に解除。
- scan/appの両OS全target clippy（`cargo clippy --locked -p nene-ledger-scan -p nene-ledger --all-targets`、Windowsは `--target x86_64-pc-windows-gnu`、末尾 `-- -D warnings`）、fmt・conformance（506ファイル）・Windows release製品ビルド成功。混在テスト追加後はそのテストtargetの両OS lintを確認し、製品コード不変の成功を再利用。
- 読み取り専用の独立レビューで具体的な不具合は見つからず、未検証だった短い行／長い行／Literalの混在を上記の回帰へ追加した。最初の新規検索テストは実際のFindPassと違い境より後を探す範囲を頭から渡して失敗したため、境の行から読む契約へ直した。テストの入れ子・長さ・変数名等のlint指摘も整理して解消し、抑制を追加していない。
- 依存・設定形式・`unsafe`・`#[expect]`追加なし。性能は [benchmarks 第29節](benchmarks.md) に分離。GUI操作・IME・倍率・人の手応えの検証には置き換えない。

## 131. 先行除外後のWindows画面で検索・中断・再検索を確認する（GitHub Issue #631・FIND-05・QLT-013・ADR 0030）

2026-12-03。main `a15b1ff` と同じ製品コードのrelease `c7e4a3b`（第29節で測定したexe、SHA-256 `e7a5e7bdcede38af70dcc0b8a47bad255a1551a45d86e720e74a9f524f94ac4d`）をWindowsで起動。第29節と同じ954,198,463バイトCSVを、専用設定・1200×800の窓で開いた。原本は編集していない。

- 索引完成後の表示は12,224,851データ行・見出し1行・10列。
- `R12224851` を検索し、「探しています…18%」を観測。完了後の詳細ペインは12,224,852行目・10列目・9文字、値 `R12224851` で、最後の行へ移動した。
- 頭へ戻って `zzznotthere` を検索。「探しています…19%」の後、検索欄に「見つかりません」、状態の行に「見つかりませんでした」を表示。
- 同じ不一致検索を再開し、10%表示でEsc。検索欄と進捗表示が閉じ、選択位置は2行目・1列目のまま。以前の不一致の知らせは状態の行に残った。
- 中断後に再び `R12224851` を検索し、20%表示の後、同じ最後の行・10列目・値へ到達。検索欄を閉じた状態でも詳細ペインを確認。未保存印なし。
- 窓をAlt+F4で通常終了し、試験プロセスの終了を確認。原本SHA-256は前後とも `5093919ab2298a17e86dc57cda88053ac1465feded8589f223a9698f8f8a42cc`、索引ファイル生成なし。途中・完了の画面9枚と観測結果を保存した。
- 製品コードは第130節の検証から不変なので、Linux/Windows各59件・lint・CLI測定は再実行していない。GUI検索時間の精密測定、IME・倍率・施主の手応えは今回の範囲外。画面の自動操作を人の受理とは扱わない。

## 132. 文字コード判別の曖昧さを開いた画面へ渡す（GitHub Issue #633・FR-002 / FR-023・ADR 0015）

2026-12-03。`guess_format` が `EncodingGuess::best()` だけを受け取り、`confident()` を捨てていた。`Guessed` と `Opened` に不確実な文字コードを保持し、`Opened::notice` → `first_document` → `Notice::ReadingUnsure` の既存の通知経路で知らせる。判別アルゴリズム・選ぶ文字コードは変えない。方言だけの通知は従来どおり、両方曖昧なら短い総合案内から二つの試読画面へ進める。バイナリ警告を優先する。

- `cargo test --locked -p nene-ledger opening::tests`：12件成功。新規3件は、CP932 / EUC-JP両成立、Windows-1252フォールバック、BOMなしUTF-16LE/BE、確信あり5例、方言との同時不確実性、バイナリ警告の優先、原本バイト不変を確認。
- `cargo test --locked -p nene-ledger-application status_line::tests`：22件成功。新規1件は開いた文字コードと選び直す入口、同時不確実性の二つの入口を確認。既存の方言だけの候補名・引用の読み方の通知も成功。
- 両packageを `cargo test --no-run --locked --target x86_64-pc-windows-gnu --message-format=json` で組み立て、Windows上で同じ2フィルタを実行：12＋22＝34件成功。案内文を短くした後は状態行22件を両OSで再実行し、実装不変の開く処理12件は再利用した。試験用ドライブ割当ては実行後に解除。
- `cargo clippy --locked -p nene-ledger -p nene-ledger-application --all-targets` と同コマンドの `--target x86_64-pc-windows-gnu`、`cargo fmt --all --check`、`make conformance`（507ファイル）、Windows release製品ビルド成功。最初の関数長lintは通知型を `ReadingDoubt` に分けて解消。文言短縮後に旧期待値が残った1件は期待値を合わせ、両OSで成功を確認した。抑制追加なし。
- Windows・1200×800の窓で、`B1 B2 B3 B4 0A` を開くとCP932の半角カナと文字コード不確実性の通知を表示。Ctrl+Shift+Pから文字コードの候補を表示し、EUC-JPを試読して開き直すと別の文字として表示され、状態行もEUC-JPへ変わった。原本は同じ5バイト。
- `a,b;c\n` と `B1 B2 ,2;3\n` の2行では、文字コード・方言の両方に確信がない旨と二つの入口が読めた。「判別」の画面にはカンマ・セミコロンが同点25%・2列で並んだ。原本バイト不変。各窓はAlt+F4で通常終了。
- 長い二つの説明の連結は状態行の端で切れたため、両方曖昧な場合のみ短い総合案内にした。方言の詳細候補は既存の試読画面で示す。単独の文字コード通知・選び直し経路が不変なので、その画面確認は再利用。最終の総合案内・方言候補は再撮影した。最終exeは6,350,079バイト、SHA-256 `d6056f8835170520a697b0934e7a7148a013f14c6a782f5d54bd908c85cedd82`。
- 依存・設定スキーマ・`unsafe`・`#[expect]`追加なし。OPEN-09全体の判別精度とJISのShift_JIS区別、IME・倍率・施主の手応えは今回の確認ではない。機能状態は変えない。

## 133. 実データ照合で製品CLIの異常終了を失敗として返す（GitHub Issue #637・ADR 0023・QLT-012）

2026-12-03。`tools/corpus/compare.py` は製品CLIの終了7を `FAIL7` と表示しても、値の `MISMATCH` だけを終了判定に使うため自身は終了0だった。既存の判定結果に `FAIL` があれば終了1へ含める。部分取得の `absent` と既存の `unknown-encoding` は明示的な除外のまま。

- 小さなCSV・1行の正解表・終了7の偽CLIによる修正前の実プロセス再現は `FAIL7 1`、元表との差1、自身は終了0。
- `python3 -I -B -m unittest discover -s tools/corpus -p 'test_*.py'`：修正前は5件中 `test_cli_failure_fails_even_when_stdout_matches` だけ失敗。修正後は5件すべて成功。完全一致→0、値不一致→1、stdoutが一致してもCLI終了7→1、未取得→0、未対応文字コード名→0と、それぞれの表示をプロセス境界で確認した。
- Linuxで実行。Python標準ライブラリのみ、テストの偽CLIと見本は専用一時ディレクトリから終了後に削除。製品コード・元の正解表・設定形式・依存・抑制は変更なし。ADR 0023とツールの説明に異常終了の扱いを明記。
- 第30節の実データ12件は `FAIL` なしで、製品と読み取りの意味も不変なので再測定しない。製品のRustテスト・Windows画面も今回の終了判定の確認には使わない。

## 134. 引数なし起動で選択を取り消すと新しい表へ進むWindows入口（GitHub Issue #639・EDIT-15・QLT-013・ADR 0028）

2026-12-03。main `2f22eb1` と同じ製品コードのWindows release `5979c06`（第132節のexe）を専用設定・引数なしで起動。ファイルや製品コードは変更せず、起動の入口だけを確認した。

- 「開くファイルを選ぶ — NeNe Ledger」のOS画面を表示。所有する起動プロセスの画面だけに取消を送った。
- 同じプロセスで「無題 — NeNe Ledger」の窓が開いた。1200×800の画面で、1行×3列、列番号1/2/3、見出しなし、最初の空セルにカーソル、状態行にUTF-8（BOM）・カンマ区切り・改行なしを確認。既定の新規表で、未保存印は無い。
- 編集・保存をせずAlt+F4で通常終了し、試験プロセスの終了を確認。選択画面と無題の表の2枚を保存した。
- 製品コード・Cargo.toml/lockは第132節から不変なので、製品の単体テスト・lint・ビルドを繰り返さない。今回の記録はWindowsの自動操作で、IME・倍率・hideの手応えを確認したものではない。
- ADR 0028の決定1が書く「選択画面の前に新規作成入口を出す」と、現行の「選択を取り消した後に新規表を出す」の差は残る。ADRのplannedとEDIT-15の実装済み状態を今回の自動確認だけで変更しない。

## 135. 取得失敗の空ファイルで再試行を妨げない（GitHub Issue #641・ADR 0023・QLT-012）

2026-12-03。`tools/corpus/fetch.py` は保存先を開いてから応答を読むため、応答読取り失敗で0バイトが残った。次回は存在だけで「既にある」と扱い、大きさ違いを表示するだけで終了0になった。取得を同じディレクトリの専用一時ファイルへ書き、応答の読取りと書込みが完了したときだけ `os.replace` で保存先へ確定する。失敗時は一時物を片付ける。

- ネットワークなしの再現で、応答readのOSError→1回目終了1・保存先0バイト、2回目終了0・既存扱い・通信呼出し累計1回だった。
- `python3 -I -B -m unittest discover -s tools/corpus -p 'test_fetch.py'`：修正前3件中、失敗後の再試行テストだけ失敗。修正後3件成功。確定失敗の後片付けも足して、最終4件成功。応答読取り失敗後は保存先も一時物も残らず、同じ保存先への次回取得は通信を再実行して完全なバイトを保存。確定時のOSエラーでも一時物を残さない。
- 既存の完成ファイルは通信せず保持、出どころの更新で大きさが変わった正常応答は従来どおり保存して差を知らせる。過去に残った不完全キャッシュを推測して削除する処理は追加しない。
- Linux・Python標準ライブラリのみ。応答はテストで置き換え、外部通信や12件の再取得はしていない。製品・正解表・設定・依存・抑制変更なし。製品のRustテストやWindows画面はこのツール変更と無関係なので再実行しない。

## 136. 保存の文字コード警告から削除済みセルを除く（GitHub Issue #645・SAVE-04・FR-023・ARC-001）

2026-12-03。`Document::unrepresentable` は同じ表せない字を含む編集の全件数を取ってから、現在の行・列に残るものへ絞って最初の位置を求めていた。Undo用に残る削除済みの編集が件数へ混ざり、2セルしか残っていないのに4セルと知らせた。現在位置があるものへ絞ってから、件数と最初の位置の両方を求める。

- 新規 `removed_cells_do_not_inflate_the_unrepresentable_notice` は修正前に4対2で失敗。行削除・Undo・列削除・Undo・行列両方削除で、件数4→2→4→2→4→1を確認。1セル内の同じ字2個は1セルと数える。すべての対象を削除すれば位置付き通知なし。削除済みの編集はUndo用に残したまま。
- `cargo test --locked -p nene-ledger-application unrepresentable` 4件、`cargo test --locked -p nene-ledger-application a_failed_save_keeps_the_edits` 1件成功。同じpackageをWindows targetで組み立て、Windows上で同じ2フィルタを実行し4＋1件成功。既存の失敗後の編集保持、最初の不適合セルへの移動、文言も確認。
- applicationの両OS all-targets clippy、fmt、conformance（507ファイル）、Windows release製品ビルド成功。最初のテストは不足importでコンパイル失敗し、直してから上記の回帰失敗を確認した。テストの変数名の隠蔽を解消して両OS lint成功。変数名だけの整理では成功済み対象テストを再利用した。
- 保存・原本・Undo履歴・文字コード判別・警告文言・設定・依存・抑制は変更なし。今回のWindows確認は単体テストの実行で、画面操作・IME・倍率・hideの手応えではない。すべての不適合文字の一覧ではなく、従来どおり最初の字を含む現在の編集セルの件数を知らせる。

## 137. 保存成功と失敗の件数を現在の表の編集でそろえる（GitHub Issue #647・SAVE-01 / SAVE-04・FR-023・ARC-001）

2026-12-03。`Document::saved` も削除済みの編集を「保存しました」のセル数へ含めていた。現在の行・列に位置がある編集と位置を返す `edits_in_table` をDocument内の1経路にし、保存成功の件数と第136節の不適合文字通知が共有する。保存内容・履歴処理・文言は変えない。

- 新規 `saved_cell_count_uses_only_edits_remaining_in_the_table` は修正前、行削除後に4対2で失敗。変更なし・行削除・列削除・各Undo・行列両方削除・全対象削除の7ケースで件数4/2/2/4/4/1/0を確認。「行と列の並びも」の有無と、保存後に編集を空にすることも確認した。
- 残る行列内の `CellValue::Absent`（末尾セルを無くす編集）は1セルとして数え、その行または列を削除した場合だけ除く。第136節の警告はTextだけを数える従来の条件を維持。
- Linuxは `cargo test --locked -p nene-ledger-application` のフィルタ `saved_cell_count_uses_only` 1件、`unrepresentable` 4件、`a_finished_save_clears` 1件、`a_failed_save_keeps_the_edits` 1件、計7件成功。Windows targetで同じ4群を組み立て、Windows上でも7件成功。
- 新規テストの入れ子をlintの上限に合わせて平らにした後は、その1件だけ両OSで再実行して成功。意味・実装不変の残り6件は再利用。applicationの両OS all-targets clippy、fmt、conformance507、Windows release製品ビルド成功。抑制は追加しない。
- 設定・依存・保存計画・原本・Undoの仕様は変更なし。Windowsは対象単体テストの実行であり、画面操作・IME・倍率・hideの手応えを確認した記録ではない。

## 138. 削除後の保存警告と成功件数をWindows画面で確認（GitHub Issue #649・SAVE-01 / SAVE-04・QLT-013）

2026-12-03。第137節のWindows release `4bcc4d6`（main `83117e4` と同じ製品コード、6,354,084バイト、SHA-256 `c277dfa9366e2c735bc3ae4d3f4211d8dab83321e667166cbea390e778a4d604`）で、専用のCP932・CRLFの小さな表だけを操作した。

- 元表は見出し `id,name` と `1,日本語` / `2,東京` / `3,大阪` の3行。画面でShift_JIS（CP932）・カンマ・CRLF・見出し1行を確認。
- 最初の2データ行のidを、それぞれCP932にないU+2603へ編集して確定。Ctrl+Home→Ctrl+-で最初のデータ行だけ削除し、Ctrl+S。残る2行のうち最初のセルへ移動し、「2行目・1列目」のU+2603を表せない旨の1セル用警告を表示。削除したセルは件数に含まれない。失敗後の元ファイル全バイトは初期値と一致し、未保存印と残る編集を保持した。
- 残る不適合セルを `fixed` へ直して確定し、Ctrl+S。「保存しました（1セル・行と列の並びも・Shift_JIS（CP932）・カンマ区切り・CRLFのまま）」と未保存印の消失を確認。保存結果の29バイトは、見出しと `fixed,東京` / `3,大阪` をCP932・CRLFで符号化した期待値と全バイト一致した。
- 1200×800の開始・警告・成功の3画面を保存し、所有プロセスだけをAlt+F4で通常終了、終了を確認。操作は既存Windows補助による自動送信。IME・倍率・hideの手応えの確認には含めない。
- 製品コード・設定・依存・スキーマ・抑制変更なし。第137節のLinux/Windows対象各7件、両OS lint・fmt・conformance・Windows releaseの成功は実装不変なので再利用。機能状態は変更しない。

## 139. Shift_JISの往復警告は書き出しだけで、通常保存には無い（GitHub Issue #651 / #652・SAVE-04・JP-02・FR-023）

2026-12-03。第138節と同じWindows release `4bcc4d6` で、専用CP932・CRLFの表（見出し `id,name`、データ `1,日本語`）のidを円記号U+00A5へ編集して確定し、Ctrl+Sで保存した。

- 確認画面を挟まずに保存成功を通知し、未保存印が消えた。保存したidは1バイトの `0x5C`。全バイトは `id,name` とU+005C＋`,日本語` をCP932・CRLFで符号化した期待値に一致した。CP932で読み戻した文字はU+005Cで、入力したU+00A5とは異なる。字体による見た目ではなく、保存バイトと復号結果で確認した。
- 編集確定後と保存後の2画面を保持し、所有GUIはAlt+F4で通常終了して終了を確認。元の資料・利用者のファイルは触らず、専用の小さな見本だけを保存した。
- appの `saving::representable` は編集した値の符号化の可否だけを見る。`core::shift_jis_roundtrip::has_risk` と明示確認は書き出しの経路で使われる。ADR0036決定6・#562は書き出しを対象とし、通常保存は範囲外だった。FEATURESのSAVE-04とJP-02をこの実装範囲へ合わせた。
- 通常保存・別名保存にも、編集セルについて既定取消・その保存1回限りの明示続行を求める方針をhideが#651の会話で承認した。実装はこれから。この記録は現状の再現で、文字が変わる振る舞いを受理・解決したものではない。製品・仕様・機能状態・設定・依存・抑制変更なし。第137節の製品検証は実装不変なので再利用する。

## 140. 通常保存・別名保存にも一回限りの往復確認（GitHub Issue #651・FR-003・FR-023・SAVE-04・JP-02）

2026-12-03。ADR0036の追記に従い、Shift_JISの現在表に残る編集セルを確認する。`TableChanges::edits_in_table` を通常保存の符号化検査・件数・成功失敗通知で共用し、往復注意集合は既存 `shift_jis_roundtrip::has_risk` を使う。削除済みの履歴とAbsentは数えず、見出し・追加行も対象。符号化不能は明示続行でも拒否する。

- 保存と書き出しのパレットを `RoundtripWarning` と `WriteKind` で共用。既定は取消。`SaveRequest` に一回の要求を保持し、別名保存の `WriteDestination` は確認前の印を保持する。明示続行で印を取り直さない。取消は編集を残し、保存して閉じる要求を解除する。
- Linux / Windowsの対象回帰は各25件成功。appの `roundtrip` 9件（新規保存6・既存書き出し3）、`a_removed_row_with_an_unrepresentable`・`save_start_failure`・`save_as_start_failure` 各1件、applicationの既存 `roundtrip` 6件・`saved_cell_count_uses_only` 1件・`unrepresentable` 4件。レビュー後に `save_roundtrip_warning_names_saving_and_both_choices` と `save_roundtrip_close_confirm_intent_opens_the_warning_once` を各OSで追加実行し各1件成功。成功済み範囲は製品実装不変で再利用した。
- 実行は `cargo test -p nene-ledger -p nene-ledger-application --locked roundtrip` と上記の名前フィルタ。Windowsは同じ2パッケージを `cargo test --no-run --locked --target x86_64-pc-windows-gnu` で構築し、Windows上で同じフィルタを実行した。ビルドだけを成功証拠としていない。
- `cargo clippy -p nene-ledger --all-targets --locked -- -D warnings` とWindowsターゲットの同じ検査、`cargo fmt --all --check`、Windows releaseビルド成功。新しい抑制・依存・設定スキーマなし。初回型検査のファクトリ名誤りとdoc・借用・テストlintを修正した。件数テストに用いたU+301Cは符号化不能だったので、符号化可能なU+FF5Eへ直し、符号化不能拒否は別に確認した。
- Windows候補の自動操作：専用CP932・CRLFの3行表でU+00A5へ編集→Ctrl+S→1セル警告と既定取消→原本全バイト不変→再要求で明示続行→0x5Cを含む期待全バイト一致。未編集の日本語・引用・行末は保持。未保存印消失と成功通知を画面で確認した。
- 同じ窓でU+203Eへ再編集すると再警告。終了確認でSを選んでも往復確認を挟み、明示続行後は期待0x7Eを保存して正常終了。別の起動では実キー相当のSendKeys Enterで終了保存を選び、警告・明示続行・期待バイト・正常終了を確認した。
- 直接WM_KEYDOWN/WM_KEYUPを送る補助のEnterでは、終了確認後にパレットが見えず待機する結果も観測した。Session入力境界の両OS回帰とSendKeys Enterは成功。直接送信の配送条件は原因未確定で、人の操作や製品全般の成功へ一般化しない。停滞した専用試験プロセスだけを終了した。最後の試験窓は正常終了。
- 読取専用の独立レビューに統合阻害の指摘なし。表示文言と終了保存経路の検証提案を上記へ追加した。Windowsの自動操作をIME・倍率・hideの手応えと同一視しない。別名保存は単体・実ファイル境界で確認し、今回のGUI操作は通常保存に限定。機能の状態値は据え置く。

## 141. HTMLとTSVを同じ値でコピーし、Excelに全セル文字列として渡す（GitHub Issue #601・CLIP-01・FR-016・KEEP-01）

2026-12-03。ADR0029の承認追記に従い、applicationの既存コピー範囲・編集値から二形式を作る。`ClipboardText` は表のHTMLを任意で保持し、欄は従来の文字列のみ。WindowsはHTMLを先に `HTML Format`、TSVを `CF_UNICODETEXT` として渡し、X11は既存二形式に `text/html` を加える。貼り付けの読み方・原本・Undoの意味は変えない。

- `clipboard_html::table_html` は全セルに文字列書式と同じ値の `x:str` 属性を付ける。属性と本文の引用符・`&<>`・タブ・CR/LFを同じ経路でエスケープ。欠けたセルはTSV同様に空。HTMLも生成途中で4 MiB上限を守り、超過した部分表は渡さない。内部ドラッグはHTMLを生成せず従来のTSV上限を保つ。
- Linux/Windows各22件成功。applicationの `copy` フィルタ16件、`dragging_the_frame` 2件、`cutting_` 2件、`a_huge_selection_is_not_copied` 1件、ui-win32の `html_clipboard` 1件。Linuxの初回 `copy` は新規2件追加前の14件、追加の `html_copy` で新規2件も確認した。同フィルタに一致したui-win32の既存キー1件もLinuxで成功（22件には含めない）。
- 実行は `cargo test -p nene-ledger-application --locked <filter>` と `cargo test -p nene-ledger-ui-win32 --locked html_clipboard`。Windowsは同packageを `cargo test --no-run --locked --target x86_64-pc-windows-gnu --message-format=json` で組み立ててWindows上で実行。値属性の追加後は `html_copy` 4件、包みの名前空間変更後は `html_clipboard` 1件を各OSで実行し、意味と経路が不変の既存成功分を再利用した。
- 新規の対象5件は、型風の値・特殊文字・日本語・欠けたセル・列順・正確なバイト上限、編集値のコピー/切り取りと履歴不変、HTMLだけ超過時の拒否と内部ドラッグの維持、CF_HTMLのUTF-8位置・名前空間・終端除外を確認。
- `cargo clippy -p nene-ledger-application -p nene-ledger-ui-x11 -p nene-ledger-ui-win32 --all-targets --locked -- -D warnings`、Windowsのui-win32 all-targets clippy、Linux debugビルド、Windows releaseビルド、`make conformance fmt-check`（509ファイル）成功。依存・設定スキーマ・新しい `#[expect]` なし。既存のWin32 unsafe区画内で形式登録と失敗時解放を追加し、OS引渡し成功時だけ所有権を移す。
- 専用UTF-8 BOM・CRLFのCSVで、見出しを除く2行×6列をCtrl+A/Cでコピー。Xvfb上のX11候補から `TARGETS`・`UTF8_STRING`・`text/html` を取得し、Windows候補から実クリップボードの二形式を取得。HTML本文・値属性・TSVを独立したPython HTML/CSVパーサで読み、両OSとも元12セルに完全一致。先頭0・20桁数字・日付風・指数風・式風・特殊文字・日本語・セル内タブ/改行・前後空白を含む。原本全バイト不変、コピー通知と範囲の画面を確認した。
- Windows候補SHA-256 `84e4be41234ee2d21a396f545179204b464b6db533893568c605f764b916e4f4` の実コピーを、専用Excel空ブックへ `Worksheet.Paste` で通常貼り付け。12セルすべて `Value2` が元文字列と一致、`NumberFormat` は `@`、`HasFormula` はfalse。ブックは保存せず閉じ、所有する製品窓も終了。人の操作・IME・倍率の確認とはしない。
- 初回は `Range.PasteSpecial(xlPasteAll)` で測り、先頭0消失・桁丸め・日付化・数式化を観測。形式順をHTML優先にしても同じだった。これは通常貼り付けのAPIと異なるため、`Worksheet.Paste` と明示HTML貼り付けを分けて測り直した。文字列形式を選んだ受け手の変換まで防ぐものではない。
- 最初のHTML本文と文字列書式だけでは、通常貼り付けでもタブ・改行・前後空白が畳まれた。専用ExcelからHTMLを採取し、pre-wrap/pre/pre要素/spacerun/改行要素/値属性/タブ表現を独立シートで比較。preは余分な行、改行要素はLFと空白のみ、値属性はタブ・CRLF・前後空白まで保持。実装した属性はtable上の名前空間だけではExcelに使われず、HTMLルートへ宣言を加えて上記の最終一致を得た。比較結果JSONの既定深度不足は深度を明示して記録し直した。
- 初回lintの関数引数数/行数・単一Range配列・doc・曖昧な変数名を、処理分離・明示slice・命名で解消。X11の窓検索はPID/名前のxdotool検索が見つけられず、専用Xサーバのxwininfoにある唯一の所有窓で特定した。失敗時も所有したXvfb/製品プロセスを片付けた。
- 読取専用の独立レビューに重大な実装指摘なし。形式選択の実測提案を採用し、最終レビュー時の名前空間追加に伴うテスト期待値の指摘は更新・両OS成功済み。X11は既存同様に接続の最大要求サイズを超える転送を拒否し、送信INCRは追加しない。任意の貼り付け先やExcel全版での解釈を保証した測定ではない。


## 142. 読み方は同じ場所・同じ原本でだけ復元する（GitHub Issue #616・FR-024・FR-023・OPEN-15）

2026-12-03。ADR0042。読み方の確定成功だけを `readings.v1.txt` 版1へ記憶する。文字コード・区切り・引用の扱い/引用符・閉じない引用符・見出しを既存型で検証し、canonicalなOSパスの可逆鍵とFileStampで照合する。自動判別のみ、プレビュー、取消、失敗は記録しない。外部更新時は自動判別と通知へ戻り、未知版/破損は通知して既存設定を保持する。既存見た目設定v1〜v3は変更しない。

- 書込みは標準File排他lockを非待機で取得して最新記録へ一件だけ反映し、同フォルダの一時ファイルを同期して既存Replacingで置換する。自分の保存後の継承は復元/確定済みの元記録との比較も行い、別窓の明示変更を上書きしない。別名保存は新しい場所へ関連付け、Exportは変更しない。1024場所・8MiB上限、無断退去なし。消去は全窓を閉じて読み方設定だけを削除する。
- Linuxの `cargo test -p nene-ledger -p nene-ledger-store reading_ --locked` はViewer6件とstore8件が成功。追加後の `cargo test -p nene-ledger-store reading_store_ --locked` は7件成功（うち新規は置換失敗保護と非UTF-8名の2件）。形式3件を合わせ、読み方関連はLinux16件・Windows15件（非UTF-8名はUnix限定）。形式試験は9文字コード×4引用方式×2閉じない引用符を往復し、破損・未知版・重複・上限を拒否した。
- `reading_memory_only_committed_choices_survive_reopening`、`reading_memory_external_change_and_corruption_fall_back_without_writing`、`reading_memory_successful_save_and_save_as_follow_the_saved_source`、`reading_memory_plain_save_and_export_do_not_create_associations` が適用/非適用と原本・設定の保持を確認。storeの独立インスタンスによる別場所更新、元記録の競合、別名先の新しい記録保護、lock競合/解放、非ASCII名、設定自身を原本として開いた場合の拒否も成功した。
- 保存結果を同期済み一時ファイルの印へ変更したため、Linuxで `cargo test -p nene-ledger-store --test saving --locked` 21件と `cargo test -p nene-ledger saving::tests --locked` 13件を実行して成功。Windowsは対象exeをOS上で実行し、reading8・Viewer memory6・saving13・exporting6・roundtrip7・reload5・opening12の57実行が成功（roundtripの1件とmemory/reloadの1件は重複）。追加の設定置換失敗1件と生成経路変更後のmemory6件だけを再実行して成功した。
- 独立した読取専用レビューで、保存完了からGUI結果受取までの外部置換が旧読み方を別原本に継承する問題と、内容不変のF5が資格を捨てる問題を発見した。前者は保存の正典経路から置換前の一時出力の印を返し、再オープン印との一致時だけ継承する修正、後者は印不変なら資格保持へ修正。`reading_memory_external_replacement_after_save_does_not_inherit` と `reading_memory_unchanged_reload_keeps_the_save_inheritance` は両OS成功。再レビューで両指摘の解消を確認した。
- X11専用Xvfbで、セミコロンCSVを開き、区切り候補pipeをプレビューしてEsc（記録なし）、確定（記録生成）、窓を終了して再起動した。同じ2セルのコピー文字列が一致し、読み方変更による原本変更なし。別内容のカンマCSVへ外部更新すると2列の通常判別へ戻り、未適用の通知を画面で確認。設定バイトは保持した。
- Windows候補SHA-256 `80c9db64db90ecb2b5f3c24699e93f7236198dc75e33d79ac9a002eaba0e91e1` を専用設定フォルダ・日本語名のCSVで実行。同じ取消/確定/再起動を確認し、F5→セル編集→Ctrl+S→再起動でも新しい印とpipe読み方を継承した。外部カンマCSVへの更新後は通常判別と通知、設定保持を確認した。両OSの画面とコピー値を記録し、所有する窓/Xvfbは終了した。IME・手操作・倍率の確認ではない。
- `make fmt-check`、`make conformance`（519ファイル）、`make lint`、`make lint-windows`、両OSの候補ビルドが成功。生成経路を明示factoryへ整理した後にmemory6件を両OS再確認した。原本の読み方・書込みの実装が不変なGUI結果と保存試験は再利用した。
- CNF-015は設定ハンドルの既存所有者storeへ責務を登録した。`reading_store.rs` の必要5 APIだけを登録し、同ファイルの直接fs::write/File::create/append/truncate/copy等と、解析担当reading_file.rsの全書込み語は拒否を維持する。`cargo test -p xtask cnf015 --locked` 6件が成功し、許可/拒否の全検出語行列を追加した。規則状態はactiveのまま、クレート丸ごとの除外や抑制は加えていない。
- 試行中の失敗：Python補助スクリプトのtypes.pyという名前が標準ライブラリを隠したため改名して再実行。初回clippyの入れ子/format追加/数値変換/未使用・冗長closure/変数名/関数長は処理分離と明示記述で修正。保存結果型の変更でテスト変数とExport補助の返り値が合わずコンパイル失敗し修正。CNF-001のDefaultとCNF-015の新担当未登録を検出し上記factory/厳密な担当登録へ変更。追加機械試験のstr参照誤りも修正。Windows試験開始前のsubst引数引用失敗はEncoded PowerShellで修正し、一時ドライブを解除した。これらは成功として数えていない。
- 依存追加・`#[expect]`追加はnone。FileStampは内容ハッシュではなく、同じ大きさ/更新時刻等の変更は検出保証が無い。Windowsの大小文字別表記は正規化結果の完全一致で、誤適用より未適用を選ぶ。ネットワークFSのロック/原子性や停電耐性は今回の試験範囲外。読み方設定の消去・上限・外部エディターとの契約はADR0042に記載。


## 143. 保存後の見出しとUndo基準を実際に書いた値へ揃える（GitHub Issue #657・FR-003・FR-006・FR-023・SAVE-04・JP-02）

- 2026-12-03。修正前のWindows画面でShift_JISの見出しをU+00A5へ変更し、往復警告を明示続行して保存。ファイルは0x5C、同じ窓の見出し編集欄はU+00A5のままだった。
- 通常保存・別名保存の既存の編集コピーを、保存の裏処理で符号化後の文字と正典の改行へ揃える。CSV引用より前に準備し、成功した出力の印とともに移動して返す。見出し・Undo基準だけを更新し、過去の入力値は保つ。失敗・取消では反映しない。削除済み行・列、未編集バイトのコピー、読み方記憶の印照合は維持する。詳細はADR0025第6節。
- 初案は保存後だけ文字を変えるものだったが、独立レビューで `¥n` がBackslash方言の改行構文へ化けることと、既存のセル内改行正規化が基準へ反映されないことを指摘されたため、引用前の準備へ改めた。再レビューは削除・並べ替え・追加行、取消・置換失敗・別名保存再オープン失敗、印の照合、履歴の過去値を読み取り確認し、新たな重大欠陥なし。
- `saved_roundtrip_` 6件：保存バイトと見出し、後の編集をUndoすると差分が空、別名保存と元バイト保持、5方言条件（RFC・QuotedBackslash・Backslash・Plain・カスタム区切り）、3改行条件（CRLF・CR・BackslashのLF）、Plainで区切りへ変わる値の拒否と編集保持。拒否でも原本は変わらない。
- 初案の見出し・Undo試験では、補正を外した負の対照で両方失敗し、補正ありで成功。試験実装の誤りも修正した：存在しない編集API/SelectionMode、索引完了前のカーソル位置、表示上の改行記号と生の編集値の比較、`column_name` のOption型。製品の条件を弱めて試験を通してはいない。
- Linux：`cargo test -p nene-ledger roundtrip` 16件、`reading_memory` 6件、`saving::tests` 13件、`cargo test -p nene-ledger-application sav` 54件、`cargo test -p nene-ledger-core cell_writing` 4件、`cargo test -p nene-ledger-store --test saving` 21件が成功。roundtripの3件はsavingにも含まれる。保存完了APIを共有する範囲と改行の正典だけを対象とした。
- Windows画面：同じ操作で出力 `5C 2C 6E 61 6D 65 0D 0A 31 2C 6B 65 65 70 0D 0A` と見出し編集欄U+005Cの一致を確認。警告・保存後・編集欄の画像、バイトとコードポイントのJSONを保存。自分の窓は終了した。
- 設定スキーマ・依存・抑制の追加なし。書き出しの別文字コード変換はこの修正の対象外。性能改善の主張、IMEと施主自身の操作確認はしていない。機械固有のログ・画像の所在は内部日報に残す。
- Windows：対象のテストexeを実行し、appの `roundtrip` 16件、`reading_memory` 6件、`saving::tests` 13件、`exporting::tests` 6件、storeの `saving` 19件が成功（Linux専用2件なし）。試験起動スクリプトで最初はapp名のハイフンと下線を取り違えてstoreだけ実行されたため、実行ログの件数で気づき修正してappを実行した。Linuxの `exporting::tests` 6件も成功。Windows GUI候補のSHA-256は `e2436be7743395b22d14b3b4d0fd189413c77abbd8abfde75160cfcfe8eb60c0`。
- `make fmt-check lint lint-windows conformance` 成功（521ファイル）、`make build-windows` 成功。保存用の差分コピーを移動して戻し、追加の全差分コピーは作らない。変換の一時領域はセル単位で、改行を含む編集値だけ元の行終端を参照する。追加の時間計測はしていない。


## 144. 保存できない文字をセルの先頭文字と取り違えない（GitHub Issue #659・FR-023・SAVE-04・JP-03・ARC-001）

- 2026-12-03。通常保存の符号化検査は書けないセル値全体を返すが、案内への変換が先頭の1文字を使っていた。Shift_JISで見出し `prefix😀` と正常な本文 `prefix-safe` を編集すると、書ける `p` U+0070を「表せない」と案内し、正常な本文まで含む2セルを数えた。保存拒否自体は動いていた。
- storeの符号化表を `encoded` と `first_unrepresentable` が共有する。案内は実際の保存文字コードで、置換なしのencoderが返す最初の符号化不能文字を使う。1024バイトの作業領域を繰り返し使い、長い正常な接頭辞も読み切る。Unicodeは全字を表せる。失敗の元データ・拒否・未保存編集保持の経路は変えない。
- `unrepresentable_notice_names_the_bad_character_after_a_valid_prefix` は通常保存と別名保存の案内文、正常なセルを含めないこと、元バイト・編集保持・保存先未作成を確認。修正済みの試験で旧先頭文字の処理へ戻す負の対照は `p` と2セルの実際の描画命令で失敗し、補正後は成功。
- `unrepresentable_character_follows_the_actual_encoding_after_a_long_prefix` はShift_JIS・EUC-JP・Windows-1252の2,048回繰返し接頭辞の後の最初の不能文字、書ける長い値、Unicode6形式を確認。Shift_JISで書ける髙・﨑・往復注意の¥を誤って不能としない。
- Linux：`cargo test -p nene-ledger saving::tests` 13件、`unrepresentable_notice_names` 1件（通常/別名の2条件）、`exporting::tests` 6件、`cargo test -p nene-ledger-application unrepresentable` 4件、`cargo test -p nene-ledger-store --lib encoding::tests` 2件、`--test saving` 21件。合計47件成功。
- Windows：テストexeでstore encoding2件・saving19件（Linux専用2なし）、appの案内1件・saving13件・exporting6件、合計41件成功。GUIは修正前の `p` U+0070・2セルと、修正後の😀 U+1F600の画像を照合。原本不変と編集欄 `prefix😀` の保持は両候補でassert。修正後候補SHA-256 `c70603bda2f7fae46ff4c23d145c64d40d0de597641d6a47bc8fd1717c9330e1`。
- 試行中の修正：試験から非公開noticeへアクセスしようとしてコンパイル失敗したため公開の描画結果へ変更。1セル時に件数を省く既存表示を試験が誤認していたため実際の仕様どおりの全文比較へ変更し、その後に負の対照を実行した。GUI補助の破棄キーをNと誤指定して終了待ちとなり、自分の試験プロセスを終了した。既存のDへ直した再試行は通常終了。これらを製品退行とは扱わない。
- `make fmt-check lint lint-windows conformance` 成功（521ファイル）、`make build-windows` 成功。依存・設定スキーマ・抑制の追加なし。一覧画面・置換候補はこの修正の対象外、機能状態は据え置く。IME・施主自身の操作・性能改善は主張しない。機械固有の証跡位置は内部日報へ記録。

## 145. 文字コードの問題を現在表の位置でページ一覧する（GitHub Issue #661・SAVE-04・JP-03・FR-023・ARC-001・BIG-04）

2026-12-03。既存の保存対象の編集セル／書出し対象の表全体を背景で検査し、コマンドパレットに対象範囲・文字コード・全件数・100件以内の位置・問題文字・コードポイントを表示する。先頭・前・次・末尾を選べ、全件へ到達する。表せない文字を優先して1セル1件とし、往復注意集合はcoreと共有する。自動置換・置換候補は追加していないため、SAVE-04・JP-03全体の状態は据え置く。

- `encoding_pages_reach_every_issue_in_table_order_with_bounded_storage` は0/1/99/100/101/257/1001件と逆順到着、`encoding_pages_before_and_last_use_absolute_ranks_without_overlap` は前・末尾の絶対順位、`encoding_pages_compare_columns_and_extreme_positions_without_incrementing` は列境界と最大位置を確認。位置の保持は最大100件。全件数は保持数とは別に数える。
- `encoding_inspection_distinguishes_current_edits_from_the_whole_table` と `encoding_inspection_maps_moved_and_added_rows_and_columns_to_current_positions` は削除済み差分を除外し、保存／書出し、物理移動、追加した行列の位置を照合する。1セルの判定と行組立ては既存経路を共有する。
- `encoding_issue_navigation_*` の3試験は表示列の並替え、複数見出しと前書き、編集中の値の保持。`encoding_inspection_reveals_an_unseen_wide_row_without_clamping_the_column` は初期表示にない100列目へ移る。見出しは本体選択を変えず、列と所在を示す。本文は対象行を先に読んで幅を知らせ、既存の移動・パレット回避を使う。
- `encoding_listing_*` は古いセッション・古いページ・完了後の遅れた進捗・失敗後の遅れた成功を破棄する。`encoding_palette_opens_from_warning_without_authorizing_a_write` は警告からの入口、検査中のEnter、所在表示、Escを確認。`encoding_page_controls_are_visible_before_issues_but_do_not_take_initial_selection` は操作項目を上に出しても最初の問題を選び、古い受取で選択を戻さない。
- `encoding_inspection_cancels_save_permission_and_after_save_close` と `encoding_inspection_releases_save_as_and_export_destinations` は通常・別名保存・書出しの許可と保存先を手放し、保存後終了を解除し、元データと編集を保ち、保存先を作らないことを確認。再保存には改めて確認する。
- `encoding_inspection_rejects_a_changed_source_before_using_a_page` と `encoding_inspection_invalidates_a_completed_page_after_source_change` は原本の開いたハンドルと現在の道筋の印を照合し、更新前の結果を使わない。`encoding_inspection_uses_current_save_encoding_after_reading_changes` はShift_JISの要求後にUTF-8へ読み直しても旧文字コードを検査に使わない。
- `encoding_inspection_reports_an_unread_long_row_instead_of_a_complete_page` は上限超過を日本語の未完了理由で案内し、部分結果を完成扱いしない。scanの `stoppable_window_*` 2試験は境界探索中の取消と通常読取りとの同値、storeの `encoding_check_job` 3試験は結果受取・取消・Dropでの合流、`encoding_check_can_stop_inside_a_large_representable_value` とcoreの `roundtrip_check_can_stop_inside_a_large_value` はセル途中の停止を確認。
- Linuxで上記の対象試験とapplication `export_planning` 9件・パレット46件・コマンド2件、store `encoding::tests` 3件が成功。Windowsでも対象のテストexeを実行し、保存13件・書出し6件を含む101件が成功。その後のセル内停止とページ操作・移動・未完了表示の変更は、変更に関係する21件＋3件で再確認した。重複する成功済み検証は再利用する。
- Windows GUIは見出しの問題へ移っても本文選択と見出しの値が残ること、257件の先頭1–100・末尾158–257・前58–157、前ページ先頭から移ったセルの隣の値が58であること、原本不変を確認。往復警告→一覧→閉じる→再保存で再び既定取消の警告になる。初回候補SHA-256 `9c4f30c7479ddfc227c3f3c122ee065cbebeaf3dcada56bca8619960ad5c7fa0`、ページ操作を上へ出した候補 `a6655363ff90a9307552974122f5251a57f991809cdc24b1678ad98807cc5442`。施主の手操作・IME・全倍率を確認したとはしない。
- 読み取り専用の独立レビューで長行の一括保持・取消待ち、読み方変更後の古い保存文字コードを指摘され、修正と試験・計測で確認した。64 MiBの漢字編集値で見つけたセル内取消待ちも修正。最終の限定レビューで追加の具体的欠陥なし。時間・RSS・修正前後・残る範囲はbenchmarks第32節。
- 試行中のコンパイル網羅漏れ、行数・ネスト等のclippy指摘、検索語の重複、項目数と検索順のテスト期待値、主要宣言の別ファイル化は規約を変更せず修正した。依存・設定スキーマ・抑制の追加なし。機械固有の証跡・試験補助の失敗・後片付けは内部記録へ残す。
- X11の専用Xvfbでも257件の先頭・末尾・前ページと、移動先の隣の値58、原本不変を確認。絵文字の字形はこのX11字体では欠落グリフになるが、一覧のU+1F600とコピー値は正しい。字形の補完は別の調査対象。試験補助はUnixソケットの接続失敗と窓検索の不一致を記録し、専用TCP接続・窓ツリーで取得して成功した。所有する窓とXvfbは終了した。
- 最終の `make fmt-check lint lint-windows conformance` 成功（535ファイル）。Linux releaseとWindows releaseのビルド成功。未読行の案内と追加/移動試験の追記後に検出された参照引数・変数名のclippy指摘も、抑制せず修正して再検査した。


## 146. 通常書き出しの連続読取りを原本バイト数でも区切る（GitHub Issue #663・SAVE-02/03・BIG-04・ARC-001/007・QLT-012/013/014）

- 2026-12-03。4096行の一括保持により、約1MiBの行が128行ある入力で最大RSS約262MiB、取消から約0.6秒待つことを実測。第145節の一覧実装から独立して通常Exportを調査した。計測条件・全3回の値・限界はbenchmarks33。
- application `RecordLookup::records_prefix` を通じ、Exportの計数/行組立ては最大4096行か原本1MiBに達した行までを受ける。scanの既存境界探索・分割を共用し、別パーサは作らない。短い非空結果は続きがあるものとして処理する。`count == 0` は空、正の件数と予算0は最低1行。
- `RecordWindow::following_mark` は完全に読めた最終行の次の目印。切詰め行には作らず、prefix取得だけが再開に使う。既存の `records` の指定件数契約は維持。
- SaveJobの同じSaveControlによる取消照会をproducerの第2引数として渡す。原本境界探索、legacy符号化の1024出力バイト単位、往復注意の1024文字単位まで接続。書込み失敗は既存sinkが保持し、最終の取消優先/一時破棄/置換保護も既存経路を使用する。
- 新しいscan試験 `bounded_prefix_counts_from_requested_row_and_includes_the_crossing_row` は予算0/境界前/一致/超過、要求前の目印、終端改行なし、件数0。`bounded_prefixes_join_to_the_same_rows_with_quotes_and_literal_rereading` は複数予算を連結して既存全件と一致。`bounded_prefix_cancellation_discards_rows_and_mark` は境界探索中の取消で部分行と目印を残さない。
- application `short_prefixes_are_not_eof_when_writing_or_counting` は1行ずつの返却でも末尾まで出力し、末尾の不能文字を含む2件と最初の位置を数える。app `bounded_lookup_continues_at_the_next_row_for_multibyte_and_literal_input` はUTF-8/Shift_JIS/UTF-16LE/BE、混在改行・空行・複数行引用・Literal再解釈で継続目印と従来読取りの一致を検査。
- Linux：`cargo test -p nene-ledger-scan windowing::tests` 7件、`--test reading` 21件、`cargo test -p nene-ledger-application export_planning` 10件、`cargo test -p nene-ledger exporting::tests` 6件・`saving::tests` 13件・`scan_lookup::tests` 1件・`encoding_inspection` 9件、`cargo test -p nene-ledger-store --test saving a_cancelled_save_job` 1件、合計68件成功。保存仕事の試験は独立取消照会を使い、書込み途中取消で既存先不変/一時残骸なしを確認する。
- Windows：cross-compileしたテストexeをWindowsで実行。scan新規3＋既存中止2、application10、app Export6/Save13/lookup1/inspection9、store取消1、合計45件成功。専用試験領域と一時ドライブ割当ては分離し、割当ては終了時に解除。UI表示の変更はないためGUIの無関係な操作試験は追加しない。
- `make fmt-check lint lint-windows conformance` 成功（535ファイル）。独立読取レビューはprefixの非EOF契約・取消最終確認・目印・書込み側借用を確認。最終レビューで重大欠陥なし、件数0の説明を明示する軽微指摘を反映した。
- 試行：producer引数追加後の旧テストclosureをcompilerが検出し修正。往復検査closure/試験loopの過剰ネストをlintが検出し、検査と試験補助関数を分離。Markのprivate constructorをappから使う案はcompileで拒否され、完全行の次の目印をscanのRecordWindowへ集約した。抑制やゲート緩和なし。初回有界化の再走査による時間増加、ビルド並行の測定やり直しもbenchmarks33へ記録。
- ADR0036に実装補足を追加。依存・設定スキーマ・機能状態・unsafe・`#[expect]`の追加なし。巨大編集値や全位置の最大取消時間、Windowsの性能は未測定。


## 147. 非文字を含む値でX11の描画を終了させない（GitHub Issue #666・ARC-001/011・QLT-012・KEEP-01）

- 2026-12-03。#665の字体調査中、UTF-8 CSV `id,memo\n1,<U+10FFFF>\n` またはU+FFFEでX11版がexit1・`Cairo(InvalidString)`になることを実測した。通常文字と絵文字の対照は生存、すべて原本不変。独立したcairo呼出しも非文字66個すべてを拒否。埋込みNULはcairo-rsのC文字列変換が受け取れないため同じ境界で保護する。
- `ui-x11::cairo_text` が通常区間と非文字/NULを借用したまま分ける。通常区間は従来の描画、非文字は枠を直接描く。元の文字列やUTF-8位置は変えない。Text、TextSpan全体、範囲のhead/through幅はこの同じ境界を使い、固定の安全な字体計測は従来のまま。
- 枠の送り幅はCharAdvancesの未計測字と同じ「0」/「国」、1/64画素への丸めと上限を用いる。clipと色を引き継ぎ、線幅を復元し、次の字の位置を明示して進める。値を別の字に置換したり、原本へ書いたりしない。
- `every_noncharacter_and_nul_are_isolated_without_poisoning_cairo`：66個とNULを先頭・末尾・連続・通常文字に混ぜ、幅と描画位置一致、続く通常文字描画、元文字列不変。`ordinary_text_is_borrowed_as_one_run_and_keeps_its_measurement`：ASCII/和文/絵文字/結合文字/非文字隣接コードポイントを保つ。
- `noncharacter_advances_match_cursor_metrics_at_every_zoom`：50/67/80/90/100/110/125/150/175/200/250/300%でカーソル幅と一致。`a_noncharacter_span_uses_original_byte_ranges_and_stays_inside_the_band`：`A + U+10FFFF + 日本語 + NUL + B` の元バイト範囲を選択し、背景の左右端とclip外の画素を確認。
- `cargo test -p nene-ledger-ui-x11 cairo_text` 2件、`... frame_surface` 6件（既存描画4件を含む）、すべて成功。`cargo clippy -p nene-ledger-ui-x11 --all-targets --locked`、`make fmt-check conformance` 成功（536ファイル）、Linux releaseビルド成功。対象はX11描画だけなのでWindowsの試験と無関係な操作は再実行していない。
- 実機X11：非文字66個＋NULのセルと、U+FFFE入りファイル名で生存。表/編集欄からの実クリップボードは元値と完全一致、検索欄への貼付後も生存、原本全バイト不変。表・編集・検索の画像を確認。候補SHA-256 `acf245f4134c8e56722973d55f4d7b9745838d6e66461d31234cac6dee11ec61`。専用プロセス/Xvfbは終了した。
- 独立読取レビューで描画/測定の集約、clip/パス/状態、位置・量子化、割当てを確認し、具体的欠陥なし。大量の非文字は1字ずつ枠を描くコストがありbenchmarks34に記録。未対応の字体を補う#665とは切り分けた。
- 試行：字体probeでcairo-rsのtext_to_glyphsを3要素と仮定してcompile失敗、実APIの2要素へ訂正。そのprobeの非文字でInvalidStringを発見し、製品で再現した。最初の描画案はglyph0を幅に縮尺する形、レビュー助言を受け字体に依存しない枠へ整理。lintが試験の結合文字リテラルの非NFCを検出し、同じ値のUnicodeエスケープへ変更。ゲート緩和・抑制なし。
- ADR0016へ実装補足。依存・設定スキーマ・unsafe・`#[expect]`追加なし。セル値や機能状態は変更しない。一般文字の字体fallback、複雑な組版、Windowsの描画変更は含めない。


## 148. X11の欠落字だけを既存字体で補完し字送りを合わせる（GitHub Issue #665・ARC-001/011・QLT-012/014）

- 2026-12-03。第145節の問題一覧でU+1F600が欠落表示となり、本文/詳細も同じことを確認。Noto Sans CJK JPではglyph0、generic sans-serifでは実glyphを持つと実測した。一方、𠮷/𩸽は基本字体にありgeneric字体には無いため、基本字体を丸ごと替えない。
- `cairo_glyph_run` が元のglyph配置と幅を共有し、欠落があるrunだけ `cairo_mapping` で単独文字のglyph index・x/y・累積advance・全体幅と一致するか確かめる。一致した場合だけ欠落の送りをCharAdvancesと同じ0/国へ合わせ、描けるならgeneric sans-serifで代替する。元配置が一致しない場合は元のglyph列と幅を維持する。単独変換はrun内の同じ文字で再利用する。
- 代替字体にも無い文字は欠落の枠。横縮尺は送り幅を合わせるが字形の張り出しを保証するものではなく、既存clipを保持する。ゼロ幅は進めない。原文字列・byte range・クリップボード・保存値は変えない。非文字保護は第147節の同じ境界を使う。
- `simple_mapping_rejects_reverse_order_adjusted_positions_and_wrong_advance` は同じUTF-8長でも逆順/位置補正/全体幅差/複数glyphを拒否。`supported_glyph_runs_keep_pixels_and_advance_of_the_existing_renderer` はASCII・和文・結合文字の従来描画と画素/送り一致。`fallback_keeps_the_font_and_advance_for_supported_and_missing_characters` は字体/位置復元とゼロ幅を確認する。
- `missing_glyph_runs_match_cursor_advance_at_every_zoom` は絵文字・未割当・音楽記号・U+FFEF/U+FFBEを全12倍率で確認。`fallback_span_uses_the_same_edges_as_the_cursor_metrics` は125%で絵文字と欠落字の元byte範囲の選択端を確認。第147節の66非文字/NUL・選択・倍率も成功している。
- 読取レビューで、U+FFEF等の直接実測範囲ではカーソルだけ旧字体幅が残ると判明。試験追加で50%の `A<U+FFEF>B` が描画832対カーソル1024 subpixelと失敗した。直接実測も共通advanceへ通して修正し、全倍率で成功。再レビューで循環呼出しが無いことと修正を確認、追加欠陥なし。
- `cargo test -p nene-ledger-ui-x11 cairo_` 7件、`... frame_surface` 8件、合計15件成功。ui-x11全target clippy、`make fmt-check conformance` 成功（539ファイル）、Linux releaseビルド成功。Windows描画は変更していないため再試験しない。
- 実機X11：表/編集/詳細/検索/文字コード問題一覧で絵文字と稀な漢字を確認。66非文字＋NUL、非文字名のファイルも併用し、表と編集のコピーは元値と完全一致、検索/一覧は生存、原本全バイト不変。画面を目視確認。候補SHA-256 `9a45253426a159d35b44b9d0a50aeda39df35e488c7cac8e6fdd66e1cdebc5dc`。この候補後の直接実測範囲の修正はUFFEF/FFBEの単体試験で検証し、不変のGUI条件を再利用した。
- 試行：クラスタのglyph数/UTF-8長だけを使う初期案は、cairo-rsが方向フラグを返さないため不十分とのレビューを受け、単独配置一致の確認へ修正。旧試験の「字体にない未割当字も元幅と一致」という期待は新しい幅補正と衝突し、通常字の画素同値/非文字分類/欠落幅一致へ分けた。Glyph/TextClusterにはPartialEqがないため型全体の比較はcompile失敗し、復元を確かめるglyph index比較へ修正。ゲート緩和・抑制なし。
- ADR0016補足、LANG-04の説明のみ更新（未着手の状態は維持）。新依存・設定・unsafe・`#[expect]`なし。一般の複雑な組版/双方向テキスト/絵文字列合成は実装しない。利用可能な字体に依存する。通常文字の追加処理と代替描画の費用はbenchmarks35に記録。

- 追加境界：generic字体が自然advance0のU+05B0を持っていても、正幅だけをsupportedとした初稿は枠へ落としていた。自然幅0も描き、縮尺は双方が正幅の場合だけ適用。`zero_natural_advance_keeps_ink_and_the_requested_cursor_width` は指定幅0/8で実glyphと画素一致、非空描画、指定した現在位置を検査する。U+05B0を既存カーソル規則も0幅と誤認した最初の試験は失敗した。coreでは1幅であり、規則は変えず自然幅と指定幅を分離して修正した。独立レビューもこの区別を指摘し、描画修正自体を確認した。

## 149. 通常保存の巨大な編集値の途中でも取消を確認する（GitHub Issue #669・SAVE-02・BIG-05・KEEP-01/02・ARC-001・QLT-012/014）

- 2026-12-03。64MiB級の編集セルで、保存仕事開始から10ms後の取消待ちがASCII約0.16〜0.18秒、Shift_JIS漢字約1.09〜1.18秒、引用符/CRLF約0.60〜0.66秒になることを実測。全試行で原本不変。入力・全値・費用と制限はbenchmarks36。
- core `text_chunks` はUTF-8の文字を切らない最大16KiB区間を返す。`normalized_value_checked` / `written_cell_checked` が改行探索・改行正規化・引用要否・出力中に停止を確認する。旧APIは停止なしで同じ正典経路を通す。CRLFを区間境界でも1個として扱う。
- appの準備は既存SaveControl照会を受け、旧来文字コードは小区間で既存encode/decodeを使う。変換結果は完了してから背景の差分へ渡し、取消時の画面値は変えない。Unicode値は符号化正規化を省く。保存前のrepresentableはfirst_unrepresentableへ集約し、全量出力の確保を避ける。削除済み行列の除外と不能文字優先は維持。
- 保存計画の通常編集・列構造変更・追加行の引用へPlanSinkの停止を通す。WatchedSinkのtextも同じ区間で書く。書込み先失敗はFileSinkの元の理由を優先し、一律Cancelledへ変えない。既存のコピー・進捗の単位・原本保護は変更しない。
- `a_crlf_across_a_chunk_boundary_is_one_break_before_quoting` は境界CRLFと漢字/引用符/バックスラッシュの具体的な出力、`large_quoted_unquoted_and_normalized_values_can_stop_inside_the_value` は先行走査後の引用/単純出力/改行変換中の中止、`a_stop_during_a_large_edited_cell_reaches_the_planner` は計画へ停止が伝わることを確認。
- `chunked_legacy_normalization_matches_the_canonical_full_value` はShift_JIS/EUC-JP/Windows-1252の全量変換と一致、`cancelled_legacy_normalization_does_not_publish_a_partial_value` は取消時に元値保持。`text_chunks_keep_multibyte_values_and_stop_after_failure_or_cancellation` は多バイト境界、全出力、途中停止、取消印と書込み失敗の区別、進捗の値を確認。既存 `a_failing_stream_replaces_nothing` に、sink失敗後に計画停止を返しても元の失敗が優先する条件を追加。
- 独立読取レビューでデータ同値/エラー優先に新しい欠陥なし。初稿の取消試験は前段走査で止まっていたため20回目まで進め、出力/改行変換の停止を確認する形へ修正。列構造変更時と原本の行幅外セルにはworker内の全量コピーが残り、今回の通常セル計測の対象外と明記する。
- 試行：lintの小型値参照と数値型の省略を抑制せず修正。最初の引用出力はASCIIの完了時間を増やしたため、Doubledは区間内の引用符の間をまとめてコピーする形に調整し、旧出力との全バイト一致と費用を再測定した。計測専用のignored試験は削除し、証跡側に断片/実行ファイルを残す。
- ADR0025へ補足。新依存・設定スキーマ・unsafe・`#[expect]`の追加なし。同期の旧来文字コード検査、差分clone、列構造変更/原本行幅外セルの全量コピーは残る。Windowsの性能や全入力の最大取消時間は主張しない。機能状態は据置。
- Linux対象試験：core `cell_writing` 6件・`row_export` 2件、application `save_planning` 19件、store `watched_sink` 1件・`--test saving` 21件、app `prepared_edits` 2件・`saving::tests` 13件・`exporting::tests` 6件、合計70件成功。引用出力の最終調整後は直接影響する保存/書出し/引用試験を再実行し、不変の準備/書込み停止試験は再利用。
- Windowsは同じ対象のexeをWindowsで実行し68件成功（Unix専用保存2件なし）。専用領域と一時ドライブ割当てを用い、割当ては解除。対象4crate全targetのLinux clippy、`make lint-windows fmt-check conformance` 成功（540ファイル）。画面の操作/保存許可は変更していないため、無関係なGUI操作は繰り返していない。

## 150. 通常保存の文字コード検査を背景へ移す（GitHub Issue #671・SAVE-02/04・JP-02/03・ARC-001・QLT-012/013/014）

- 2026-12-03。第149節で残ったShift_JIS巨大編集値の開始前同期検査を、SaveJobの同じworkerへ移した。`spawn_prepared` は検査成功後に既存のproducerを受け、一時ファイル作成/保存先検証より前に検査する。従来の `spawn_streamed` もこの経路の検査なしwrapperで、別の保存経路を作らない。
- 符号化不能は既存 `first_unrepresentable_checked`、往復注意はTableChangesのchecked入口を通じ同じ文字集合/現在表の位置を使う。全セルの符号化不能検査を先に行い、削除済み履歴を除く。取消と問題なしを区別し、途中件数を返さない。不能文字結果は実際の1文字だけを持ち、通知時の再符号化と巨大値cloneを避ける。画面で位置/件数を探す既存contains走査は残る。
- Viewerの `active_save` は一回のSaveRequestを保持し、背景の往復警告だけpendingへ渡す。別名先の印は更新しない。取消/失敗/成功で要求を消費し、再保存は再検査。既存の保存値正規化・Undo基準・読み方継承は変えない。
- `background_inspection_rejects_before_target_validation_or_temporary_creation` は存在しない親フォルダでも検査の不能/往復注意が先で、フォルダ/一時ファイルが作られないこと。`cancellation_during_background_inspection_suppresses_a_late_warning` は検査に入ったことをchannelで確認して取消し、遅い警告を破棄する。`background_checks_stop_inside_values_and_report_only_the_problem_character` は巨大値内の符号化/往復注意取消と、正常接頭辞後の😀だけを返すことを確認。
- `a_save_warning_keeps_only_an_accepted_close_request` はSave中のAsking解除、AfterSave維持、Finished拒否と非保存中のAsking不変。`background_save_warning_preserves_after_save_and_explicit_continue_finishes` と `background_save_warning_does_not_reopen_a_finished_window` は実際の背景結果と保存/終了を照合。既存のAfterSave処理がEscを先にStayへしていた経路も修正し、`escape_cancels_saving_while_waiting_to_close_and_preserves_edits` で終了待ち解除/編集保持を確認。
- 最終レビューで「workerが警告を確定した後・未回収でEsc」の境界を発見。修正前 `cancellation_after_completion_discards_only_an_undelivered_warning` がRoundtripCells対Cancelledで失敗。take_result/wait共通の回収で取消済み警告だけを破棄し、同試験でpoll/wait両方と保存成功/I/O失敗の保持を確認。再レビューで追加欠陥なし。
- Linux対象フィルタ計80件の実行成功（roundtrip内のsavingとの重複を含む）：app saving14/roundtrip16/encoding_inspection9/notice1/background2/reading_memory6/start failure各1、store保存23/未回収警告1、application状態1/Esc1/Export中close4。Windowsは同じ対象78件成功（Unix専用保存2件なし）。変更していない成功条件は再利用し、未回収警告修正後は当該試験とroundtripを再実行した。
- Windowsの実画面：Shift_JISへ読み替え、見出し¥でCtrl+S→背景警告→既定Enter取消、原本全バイト不変と編集¥保持。再度Alt+F4→保存→背景警告→明示続行で保存/終了し、見出しだけ0x5Cになった期待バイトを照合。両警告画像を目視。候補SHA-256 `713568e57d47ba4274d1ed9c653d513e49e6d6516081b4f350e70f136aea0c71`。所有プロセスは終了、一時ドライブ割当てを解除。IME/倍率の施主操作の代わりではない。
- 対象3crateの全target Linux clippy、`make lint-windows fmt-check conformance` 成功（540ファイル）、Windows releaseビルド成功。新依存・設定スキーマ・unsafe・`#[expect]`なし。ADR0025補足、機能状態は据置。
- 試行：最初のproducer先頭案は保存先確認/一時作成の後になりエラー順が変わるため、レビュー後worker内のstore前へ移動。既存試験の同期結果前提は背景完了待ちへ変更。通知1件/一覧2件の初回失敗は待ち不足で、修正後成功。文字列置換補助がrustfmt改行に一致せずAssertionErrorとなり、その試行は新試験0件だったため成功証拠にせず、範囲指定で再適用し実行した。ネスト・shadow・試験の複雑度lintは抑制せず整理。性能と残る同期clone/通知位置走査はbenchmarks37。

## 151. 文字コード問題の置換候補を参考情報として示す（GitHub Issue #673）

2026-12-03。SAVE-04・JP-03・FR-023・ARC-001/007/011・QLT-012/013。候補の生成、一覧表示、コピーだけを追加し、編集・保存は既存の明示操作に任せる。

- `cargo test --locked -p nene-ledger-core shift_jis_roundtrip` 2件、`-p nene-ledger encoding_` 15件、`-p nene-ledger-application encoding_` 15件、同 `palette_layout` 7件、Linux計39件成功。Windows向け同対象をビルドし、Windows上で同39件成功。小窓の期待値修正後は影響するapplication22件だけを再実行し、core/app17件の成功を再利用した。
- `encoding_candidates_use_the_actual_mapping_and_stable_readback` はShift_JIS/EUC-JPの写像差候補と実読戻し、Windows-1252の対象依存、逆提案なしを確認。`encoding_candidates_do_not_guess_names_emoji_or_already_stable_text` は絵文字・固有名・既に安定した文字やUnicode出力で不要な候補を出さないことを確認。符号化失敗の数値文字参照は候補にしない。
- 既存の全件計数・100件ページ・追加/移動行列・見出し・世代照合・原本変更試験を再利用。候補はページ確定後に保持する問題の1文字だけから作り、候補用に全文を再走査しない。
- `encoding_candidate_copy_is_reference_only_and_stale_pages_cannot_copy` はコピー/Enter移動と検査中・失敗後の拒否、`encoding_candidate_copy_preserves_edits_and_rejects_a_changed_source` は実ファイルの原本不変・差分保持・保存許可なし・外部変更後のコピー拒否を確認。
- `encoding_candidate_hint_preserves_navigation_and_fits_before_the_issue_rows` は通常窓と640×240の小窓で候補と問題行が収まることを確認。独立レビューで固定5行が小窓の問題行を押し出すP2を発見し、修正前の失敗試験を残した。高さに応じ補足を1〜5行に縮め、候補と意味への注意を優先した。再レビュー追加欠陥なし。
- Windows実行候補のSHA-256 `5e23cdbd7241472ee9f692ded0878abbc1708e383587c28da42a17ae0286f5ee`。Shift_JISを選び、見出しU+301Cの候補U+FF5Eをコピー、640×240へ縮小してEnter移動後も見出しU+301Cを保持、絵文字の候補なしでクリップボードを保持、U+00A5の読戻し候補U+005Cをコピー、原本全バイト不変を実操作で確認。通常/小窓/候補なしの画像も確認した。IMEや施主自身の手応えの代わりにはしない。
- 対象core/application/app全target clippy、`make lint-windows fmt-check conformance` 成功（542ファイル）。依存・設定スキーマ・unsafe・`#[expect]`追加なし。ADR0036とFEATURESへ説明を追記。機能状態は限定候補の適用範囲を残して記録する。
- 試行記録：最初のpackage名誤りを訂正。小窓修正後は省略文言の古い期待値でLinux/Windowsとも失敗し、表示方針に合わせて修正。後続成功コマンドの終了値で先行失敗を見落とした報告も訂正し、以後は失敗で後続を止めた。引数5/4のlintは寸法の組へまとめ、抑制せず解消。
- 費用はbenchmarks38。候補は同じ意味の保証でもセル全体の問題解消でもない。一般的なUnicode正規化や似た漢字の辞書は導入せず、候補なしが正常な結果になる。候補後も往復注意が残る場合があり、保存前検査を省略しない。

## 152. EUC-JPの読み戻し変化も保存前に確認する（GitHub Issue #675）

2026-12-03。FR-023・SAVE-04・JP-02・ARC-001/007/011・QLT-012/013。実際に変わる円記号・上線・マイナスを、既存の保存確認と問題一覧へ接続した。

- 変更前 `a20983cc` でEUC-JP書き出しの未確認要求が `Ok(())` になり、元の `¥‾−` が `5C 7E A1 DD` として書かれることを失敗試験で再現。通常保存の注意件数も0だった。出力先と原本のバイトを証跡へ保存した。EUC-JPの対応範囲は既存の符号化表の実読み戻し3字で、Shift_JISの6対すべてを警告対象へ広げない。
- Linux対象コマンド：`cargo test --locked -p nene-ledger-core shift_jis_roundtrip` 4件、app `euc_jp` 4件・`roundtrip` 18件・`encoding_` 16件・`background_checks` 1件、application `roundtrip` 8件、計51実行成功（フィルタの重複を含む）。同じWindows対象をWindows上で実行し計51実行成功。表示文言変更後は影響するapplication8件と画面を再実行し、不変の符号化/保存境界の成功を再利用した。
- `euc_jp_warns_only_for_the_three_actual_readback_changes` は3字と読み戻し先/安定した「～」の区別、`roundtrip_non_japanese_encodings_short_circuit_but_keep_cancellation` はUnicode/Windows-1252の不要警告なしと取消保持。旧Shift_JIS集合と巨大値の途中停止も同じ試験で固定。
- `euc_jp_save_roundtrip_counts_edits_and_checks_unrepresentable_first` は現存編集セル/削除行列/追加行/不能優先。`euc_jp_roundtrip_warning_writes_nothing_until_explicitly_confirmed` は拒否時出力なし、明示続行、期待読戻し、次の要求でも再確認。`euc_jp_encoding_inspection_matches_the_encoder_and_current_table` は保存/書き出しの一覧件数・位置・候補と実encoder/decoderの一致。`euc_jp_save_and_save_as_require_one_confirmation_and_keep_edits_on_cancel` は通常/別名保存で既定取消・編集保持・成功後見出しを確認。
- 既存Shift_JISの外部変更/保存先印/続行許可/原本不変を同時に検証。独立読取レビューで追加欠陥なし。途中停止をOptionへ落とす呼出し元も外側の取消確認で部分結果を破棄する。
- Windows実行候補SHA-256 `af567da75b16f422a9274ee0af62a9bb96b11ee9bbee49eb3a24a02dcd309ece`。EUC-JP選択→見出し `¥‾−` 編集→Ctrl+S確認→既定Enter取消→原本全バイト/編集コピー保持→保存して閉じる→再確認→明示続行→終了を実操作。期待先頭 `5C 7E A1 DD` と出力全体が一致。最終確認画面のEUC-JP見出しも画像で確認した。
- 対象core/application/app全target clippy、`make lint-windows fmt-check conformance` 成功（542ファイル）。新依存・設定スキーマ・unsafe・`#[expect]`なし。ADR0036/FEATURES補足、機能状態の値は維持。
- 試行：複合試験のネスト/複雑度を補助関数と出力先の事前選択へ整理し、条件を減らさず再確認。初回Windows画面でShift_JIS固定の見出しを発見し、実対象encodingを表示専用scopeへ渡した。最初のqueryへの格納は既存のquery空契約の試験で失敗したため採用しない。引数更新漏れとno_stdテストのToOwnedも修正。いずれの失敗ログも保持。
- 限界：EUC-JPの一般的な受け取り側差まで保証しない。Unicode/Windows-1252を含む全文字の網羅検査でも、Windows性能/IME/施主の手応えの確認でもない。局所の判定費用はbenchmarks39。

## 153. 検索・全部置換のセル内取消（2026-12-03・GitHub Issue #677）

- 対象: FR-008/010、FIND-01/02/03/05/06、KEEP-01、QLT-008/013/014、ADR0014/0030/0031。巨大な原本行の編集値を照合中、workerの取消がセル処理終了まで届かないことを実RangeJobで再現した（[benchmarks第40節](benchmarks.md#40-巨大な編集セルを検索置換しているときの取消2026-12-03github-issue-677)）。
- 経路: RecordFoldのchecked入口→FindFold/ReplaceFold→FindScope→FindQuery/折畳みへ同じ取消照会を通す。Breakは不一致/完了と区別してFoldChunkからRangeOutcome::Cancelledへ返す。旧APIは同じ実装へ委譲する。文字の結合・元byte範囲・前後方向・表示列順・削除行除外・検索意味を維持する。保存や編集適用の経路、設定/依存/unsafe/expectは増やしていない。
- LinuxとWindows実行は各118件の対象フィルタ実行が成功（重複フィルタ込み）。core `find_query`24、`find_folding`5、application `find`27/`replac`29、app `fold::`16/`cancellation`2、scan integration `--test folding`14、scan `repeated_cell_checks`1。コマンドは各crateへの `cargo test -p <crate> <filter>`、scan integrationは `cargo test -p nene-ledger-scan --test folding`。Windowsは同じ対象をcross-buildしたexeから実行。不変部分の成功を再利用し、worker進入合図の試験をBarrierから期限付きchannelへ変えた後はその1件を両OSで再実行した。
- 新しい試験: `checked_folding_discards_partial_values_on_cancellation`、`checked_folding_stops_inside_a_value_and_keeps_joined_character_boundaries`、`checked_matching_cancels_inside_ascii_unicode_and_regex_preparation`、`checked_search_keeps_matches_crossing_the_internal_boundary`、`a_long_needle_can_start_between_the_search_windows`、`checked_replacement_discards_output_when_cancelled_late`。カナ＋濁点、小文字展開、区間をまたぐ一致、長い検索語、途中の出力破棄、既存regex/capture結果を確認。
- appの `find_cancellation_inside_an_edited_value_is_not_a_completed_search` / `replace_cancellation_inside_an_edited_value_discards_the_partial_change`、scanの `a_job_cancelled_inside_a_record_discards_even_a_finished_fold` でセル内の取消を外側へ返し、途中結果を完成扱いしないことを確認。`repeated_cell_checks_do_not_repeat_progress_notifications` で同じ進捗の通知を繰り返さず取消は届くことを確認した。
- 独立レビューで全体一致の短い置換結果が元セル長のcapacityを保持する新規退行を検出。全体一致だけ置換値長で確保し、`a_whole_cell_replacement_keeps_only_the_replacement_capacity` で64KiB→xの結果capacityが1024未満であることを確認した。正常完了時の置換費用増加と、長い検索語も別途計測。性能改善の主張は取消の上記条件だけ。
- 試行: 初期計測の `let _` はdrop lintで失敗し名前付き束縛へ修正。scanの最初の `range_folding` フィルタは0件で、成功件数に含めず実integration targetを実行。型の複雑さ・引数数・ネスト・試験/FindFoldの複雑度・変数shadowは抑制せず型alias/役割整理/tuple/試験分割で解消した。core/application/scan/app all-target clippy、Windows lint、fmt-check、conformance（543ファイル）成功。全件回帰は実行していない。
- 残る境界: 正規表現エンジンと補間内部、大きな確保/解放、長い検索語単位の比較。追加行の検索/全部置換はDocument側同期処理で、#678で別途調査する。GUIの応答時間、Windows性能、hideの手応えを今回確認済みとはしない。機能の状態値は据置。

## 154. 検索・全部置換の追加行と確認文を背景で仕上げる（2026-12-03・GitHub Issue #678）

- 対象: FR-008/010、FIND-01/02/03/05/06、KEEP-01、ARC-001/007/011、QLT-008/013/014、ADR0014/0030。16MiB追加セルの結果受取が検索約123〜139ms・全部置換約2.6秒を要することを再現し、完成済みセルの内訳分類だけでも約1.24秒かかることを確認した。条件・全試行はbenchmarks第41節。
- 原本のSplitJobを統合した後、既存RangeJobの生成・取消・回収経路でcompletionを一度だけ実行する。追加行の照合/置換、原本を合わせた100万セル上限、内訳分類、確認用表示文字列を完成してからDocumentへ渡す。FindScopeは原本part間でArc共有し、追加行用の巨大値の別cloneを増やさない。確認文は再描画ごとに再集計せず借用する。
- SearchStampで要求番号と編集世代を確認する。古い結果で新しい要求を取り出さない。FinishingJobは原本完了後の引継ぎ前と、仕上げ完了・未回収の取消も破棄する。追加行の範囲・前後・折返し、原本と追加行の表示位置比較、分類代表の順位/同数時の選び方、確認後の適用・一回Undoは既存経路を維持。
- 専用試験: `an_empty_source_still_finishes_exactly_once`、`cancellation_before_handoff_never_starts_the_completion`、`cancellation_after_completion_discards_the_finished_value`。`an_old_find_completion_cannot_consume_a_new_request_at_the_same_revision` と置換版で同じ編集世代の再要求を検証。`added_only_and_source_matches_use_display_order_in_both_directions`、`an_added_only_replacement_prepares_values_and_the_same_confirmation_lines`、追加セル内取消2件、`source_and_added_changes_share_the_one_million_cell_limit` を追加した。
- coreの最初の表記違い検出は既存の一致範囲訪問を共有し、最初の必要な表記だけで止める。表示切詰めは制御文字・結合文字・ちょうど幅以内の値との同値試験、長い通常値の早期終了とゼロ幅列の取消試験で確認。既存のPairGroup全値は変えず、背景で表示文字列まで作った後に解放する。
- Windows実行: core `find_query`26、scan `range_job::`3/`--test folding`14、app `find_fold::`6/`replace_fold::`2/`finishing_job::`3、application `find`30/`replac`37/`source_and_added_changes`1、計122フィルタ実行（重複あり）が成功。Linuxは同じ変更境界を各実装段階の対象フィルタで確認し、変更されない成功を再利用した。全件回帰は実行していない。
- 試行: 初回計測のCellRow型変換を修正。公開フィールドdoc不足・入れ子・セミコロン・不要な値渡し/借用・試験行数・shadow・整数型推論を抑制せず整理。初回conformanceで結果型の同居とDefault派生が拒否されたため、1ファイル1主要宣言と既存factoryへ合わせた。誤ったpackage名/存在しないpython名、試験のControlFlow import不足、CellRowの存在しないconstructorで失敗した試行は修正して再実行し、失敗を成功件数へ含めない。ログと一時計測コードは内部の試行記録へ保持。
- 保存/設定schema/依存/unsafe/`#[expect]`の追加なし。M2機能の状態値は据置。正規表現内部・巨大な確保解放・長い比較・原本part回収などの限界はbenchmarks第41節。Windows GUIの応答時間やhideの手応えを確認済みとはしない。

- 追加の合成ルート試験 `added_search_and_replace_use_the_background_pipeline_without_writing_source` をLinux/Windowsで各1件実行。実Reader/SplitJob/completionから追加行の検索、確認前の値保持、置換、一回Undo、原本全byte不変を確認した。Windows対象実行は計123件。対象all-target clippy、Windows lint、fmt-check、conformance（550ファイル）成功。型分離後も製品コードのWindows組立と追加試験を実行し、変更のない試験結果は再利用した。読み取り専用の独立レビュー2回で修正必須の追加欠陥なし。

## 155. Ctrl+Enterの入力上限を貼り付けと揃える（2026-12-03・GitHub Issue #681）

- EDIT-02・CLIP-03・KEEP-01・FR-005/016・ADR0029決定4/6・QLT-012/013。変更前 `cae924b` で2セルを選び、欄の値を64MiB+1byteにしてCtrl+Enterすると、拒否を期待した試験が `ReadPasted { first_line: 0, count: 2 }` で失敗した。既存64MiB上限は通常貼り付けの入口にしか無く、一括入力では調べていなかった。
- 複数セルの範囲入力では、欄の値の複製・原本読み取り・欄を閉じるより前に共通の `MAX_PASTE_BYTES` とUTF-8 byte長を比較し、超過なら既存TooLarge案内を返す。セル・履歴・入力欄は保持する。単一セル確定、見出し改名、原本行の直接編集の分岐は変えない。入力64MiBを展開後の総byte量の上限へ読み替えてはいない。
- `cargo test -p nene-ledger-application ctrl_enter --lib` はLinux8件成功。Windows targetで同じapplication test exeを組み立て、Windows上でも `ctrl_enter` 8件成功。新規3件は `ctrl_enter_rejects_more_than_64_mib_and_keeps_the_field`、`ctrl_enter_accepts_exactly_64_mib_and_returns_the_field_if_reading_fails`、`ctrl_enter_limits_utf8_bytes_instead_of_character_count`。ちょうど上限の受理・1byte超過・日本語のbyte長・拒否時の欄/履歴保持を確認し、既存の範囲入力とUndo・単一セル・見出し改名・パレット確定も同じフィルタで確認した。
- application all-target clippy、fmt-check、conformance（550ファイル）成功。対象外の全件回帰やGUI性能計測は実行していない。保存/設定schema/依存/unsafe/`#[expect]`追加なし。FEATURES状態値据置。試験コードの失敗再現と実行ログは内部試行記録へ保持。

## 156. 切り取りの重複移動を参照表で確認する（2026-12-03・GitHub Issue #683）

- EDIT-16・UNDO-01・KEEP-01・FR-005/016・ADR0029決定5・QLT-008/012/013。既存の下方向重複の具体例を補うため、4×4表の小さい矩形を全有効な移動元・移動先へ動かし、移動前snapshotから作る参照表と比較した。製品コードの不具合は今回の条件では見つからず、試験だけを追加した。
- 条件は1〜3行×1〜3列、各矩形が表内に収まるすべての移動元/先、編集値あり/なし、行0を末尾へ移し列順を[3,1,0,2]にした初期状態あり/なし。合計3,364条件。上下左右・対角・非重複・同じ場所を含む。値はタブ・二重引用符・改行を含む固有文字列で、貼付け前のTSV往復も通す。
- 期待値は元のsnapshotの対象を空にし、元snapshotの値を先へ写すだけで作る。製品の重複除外集合や履歴生成のロジックは参照しない。切り取っただけでは値が不変、貼付け後の全セル一致、1回Undoで移動前/1回Redoで移動後へ全セル復元、同じ場所では履歴世代不変を確認した。既存編集値がある場合もUndoはその値まで戻る。
- `cargo test -p nene-ledger-application every_small_cut_overlap --lib` はLinuxで1試験内3,364条件成功。同じapplication test exeをWindows向けに組み立て、Windows上でも同フィルタの1試験内3,364条件成功。対象名は `every_small_cut_overlap_matches_snapshot_move_and_one_undo_redo`。application all-target clippyは両ターゲット成功、fmt-check、conformance（550ファイル）、差分空白も成功。試験の意味が不変のコメント整理後は結果を再利用した。
- 試行: 初回はno_stdのToString import不足でコンパイル失敗。修正後の1,682条件成功に表示順変更を足して3,364条件も成功。永続化のlintで入れ子・関数の行数/複雑度・str_to_stringを検出したため、初期化/期待表/試行を分けてString::fromを使い、整理後に同じ3,364条件を再実行した。抑制で規約を緩めていない。
- 限界: 行列順は試験の初期状態として設定しており、GUIでの並べ替え操作やOSのクリップボード取得を試験したわけではない。表外への追加行列・欠落セル・全サイズ/全文字は既存の個別試験と分ける。製品挙動/設定/schema/依存/unsafe/`#[expect]`の変更なし。FEATURES状態値とM2の完了判断は据置。

## 157. 構造変更の保存後も編集世代を進める（2026-12-03・GitHub Issue #685）

- FIND-01/02/05・UNDO-01・KEEP-01・SAVE-01・ADR0024/0027/0030・QLT-012/013。変更前 `628b2fa` で検索開始時のrevision0の完成値を保持→先頭に行挿入→保存成功→古い完成値を受け取ると、選択が行0から旧表示位置の行1へ移る失敗を再現した。全部置換でも同じ順で、古い原本同一性に対する置換確認文が残ることを失敗試験で確認した。
- 原因は構造変更後の保存が履歴を `EditHistory::empty` へ差し替えて世代0へ戻し、既存SearchStampの世代と再一致したこと。`clear_after_save` は既存advanceで世代を進めた後、同じempty factoryでUndo/Redo・原本基準・書き直し幅を破棄し、進めた世代だけを保持する。別の世代カウンタは増やさず、検索と置換の既存受取時照合へ接続した。
- `a_find_completion_from_before_structural_save_is_discarded` と置換版で保存前の完成値を拒否し、選択/編集を変えず、置換確認も出さないことを確認。`clearing_after_save_advances_revision_and_forgets_steps_and_source_values` でUndo/Redo両方がある履歴を破棄しても世代が進み、次の編集は新しい原本基準を使うことを確認した。
- Linux: `cargo test -p nene-ledger-application structural_save --lib` 2件、`edit_history`5件、`saving`15件成功。Windows targetで同じapplication test exeを組み立ててWindows上で同じ3フィルタを実行し、各2/5/15件成功（計22フィルタ実行、重複あり）。通常セル保存後Undo、構造変更後の履歴破棄、保存状態の既存試験を維持。GUIや実ファイルの再保存を今回の試験で行ったとはしない。
- application all-target clippy、Windows lint、fmt-check、conformance（550ファイル）、差分空白が成功。読み取り専用の独立レビューで、世代更新・旧原本基準破棄と通常セル保存経路の不変性を確認し、追加欠陥なし。初回の検索/置換試験は意図した不一致で失敗し、修正後に成功した。成功済みの不変試験は再利用し、全件回帰は実行していない。
- 構造変更後に履歴を残さない仕様は変更しない。設定/schema/依存/unsafe/`#[expect]`追加なし。FEATURES状態値据置。世代は従来と同じu64のwrapping incrementで、無限長の実行での一意性を保証する変更ではない。

## 158. OSコピー失敗時に入力欄の切り取りを確定しない（2026-12-03・GitHub Issue #687）

- EDIT-01/16・CLIP-01・KEEP-01・ARC-011・QLT-012/013・ADR0026/0029。変更前2faa33dで、入力中の「ab\ncd」を全選択してCtrl+Xし、OSへ渡す文字列を受け取っただけで入力欄が空になる失敗を再現。Windowsの書込み失敗は無視され、X11の所有権取得falseでも入力だけ削除されていた。
- Session::clipboard_writtenで、UIが直前のコピー成否を次のイベント前に一度戻す。FieldClipboardが欄の選択削除を保留し、成功後だけ既存の選択削除へ進む。失敗時は値/選択/未確定状態を保持し、表の切り取り枠を解除して状態行に失敗を表示。表の移動は従来どおり貼付け時、内部ドラッグはOS非経由を維持する。
- LinuxとWindowsそれぞれ `field_cut`3件、`clipboard_failure`1件、`in_the_field`2件の計6件成功。成功前の値保持、失敗後の値と選択保持、失敗後の重複通知で削除しないこと、成功の重複通知で追加削除しないこと、表Cut失敗後の貼付けが元セルを消さないこと、既存欄コピー/切り取りを確認した。
- Windows release実行で別プロセスがOpenClipboardを保持してCtrl+Xを失敗させ、失敗表示を画面で確認。解除後Ctrl+Cの取得文字列が入力中のunsaved-textと一致し、選択も残っていた。同じ選択でCtrl+Xを再試行して同じ文字列を取得、続けてZを入力/全選択コピーするとZだけになり、成功時の削除を確認。元CSV全byteは不変。所有する試験プロセスは終了し、ロックはfinallyで解除。
- application/app/ui-x11のall-target clippy、Windows lint、fmt-check、conformance551ファイル、差分空白成功。読み取り専用独立レビューは追加欠陥なし。状態/選択の単体試験はWindows上でも実行し、GUI失敗はWindowsで確認した。X11の所有権取得失敗の実機再現は未実施。
- 試行: 初回再現は意図した失敗。追加試験の存在しないHome variantと、overlayのみを読むhelperで未変更原本値を期待した誤りを修正。lintでbool数と関数行数を検出し、コピー待ちをFieldClipboardへ集約、既存配色通知をhelper化。新型のClone/Eq派生漏れを修正し再検証。抑制やゲート緩和なし。
- 依存/schema/unsafe/#[expect]追加なし。コピーの形式/上限は不変。OSへの複数形式転送中の部分成功は巻き戻せないが、失敗時に入力を消さない。埋込NULなど形式自体の表現境界は別調査。FEATURES状態値とM2判断は据置。

## 159. WindowsのNUL終端コピーで値を短縮しない（2026-12-03・GitHub Issue #689）

- CLIP-01・EDIT-01/16・KEEP-01・ARC-011・QLT-012/013。変更前b0765ceのWindows実機でNUL入りCSVを明示的に開き、値a\0bをF2→全選択→Ctrl+Xすると、欄が空なのにclipboard取得値はaの1文字になることを再現。元CSVは未保存で不変。OSのAPI成功だけでは形式内の短縮を検出できなかった。
- Win32 clipboard::putのUTF-16準備で埋込NULを拒否する。OpenClipboard/EmptyClipboardやHTML形式登録より前なので既存clipboardを変更しない。既存Session失敗応答により欄の値と選択を保持し、表Cutも解除する。値のNUL除去・置換・独自形式追加は行わず、X11のUTF8_STRING経路は変更しない。
- Windows上の `nene-ledger-ui-win32` test exeで `clipboard::tests::`2件成功。NULのみ/先頭/中間/末尾/日本語/絵文字混在の拒否と、通常の漢字・絵文字・CRLFおよび空文字の正確なUTF-16単位/終端を確認した。
- Windows release GUIでNUL入り表コピーと編集中Cutの両方を拒否し、先に設定したsentinelのclipboardが不変であることを確認。欄は3文字のままで失敗を表示し、通常の先頭aだけはコピー成功。再度全選択Cutを拒否→選択末尾へ移動→Z追加→確定保存するとa\0bZの全文が書かれ、NULと後続文字が欄に残っていたことを確認。コピー失敗だけでは原本全byteは不変。保存は専用試験CSVに対してのみ実行。
- ui-win32 Windows all-target clippy、Windows release組立、fmt-check、conformance551ファイル、差分空白成功。Linuxの製品経路は変更していないため無関係な回帰を実行しない。小さい形式検査の修正なので追加独立レビューは付けず、OS操作前の位置と既存失敗経路の接続を自己確認した。
- 試行: 最初のGUI probeはNUL読込警告を通過せず、旧clipboard値を読んだだけだった。画像で判明したため無効とし、明示開く操作を足した再試行のみを再現証拠とした。修正後の単体・GUI検証は成功。
- 依存/schema/unsafe/#[expect]追加なし、FEATURES状態値据置。Windows標準形式で表せない値を拒否する保護で、NULを外部アプリへ転送できる新形式は提供しない。参照：[Microsoft Standard Clipboard Formats](https://learn.microsoft.com/en-gb/windows/win32/dataxchg/standard-clipboard-formats)。

## 160. 編集欄のCRLFコピーで改行を増やさない（2026-12-03・GitHub Issue #691）

- EDIT-01/10・CLIP-01・KEEP-01・ARC-001/011/012・QLT-012/013・ADR0026/0029。変更前1bfc487でFieldClipboardへa\r\nbを渡すとa\r\r\nbになる失敗を再現。F2は原セル値を保持しているため、単純なLF→CRLF置換で原CRLFのCRが重複していた。
- core::cell_writingの既存broken正規化をnormalized_line_breaksの入口から共有し、欄コピーにも使う。CRLFを一つとしてCR/LF/CRLFをCRLFへ揃え、改行以外は保持。制御文字除去を伴うpasted_textはコピーに使わない。保存側の走査実装、表TSVのセル値は変更しない。
- Linux/Windowsともapplication `field_clipboard`3件、core `cell_writing`6件の計9件成功。原CRLF、混在/連続改行、タブ/NUL/制御文字/漢字/絵文字保持、Documentで3回コピー貼付けしても改行を増やさないことを確認。既存保存側の引用前正規化・区間境界CRLF・巨大値取消も成功。
- Windows release GUIでCRLF入りCSVセルをF2で開き、全選択コピー/貼付けを3回繰り返した。毎回OS clipboardはa・CRLF・bと完全一致し、原本全byteは不変。所有する試験GUIを終了。人の操作感や全文字列の網羅ではなく今回条件の実測。
- core/application all-target clippy、Windows lint、fmt-check、conformance551ファイル、Windows release組立、差分空白成功。追加往復試験の整数型fallback指摘は0_u8へ修正。挙動不変の型注釈/文書変更ではLinux成功結果を再利用した。最初の再現は意図した失敗、修正後は成功。
- 依存/schema/unsafe/#[expect]追加なし。小さい共通処理への接続なので追加独立レビューなし、自己確認と両OS対象検証を実施。FEATURES状態値据置。欄貼付け時にLFへ揃える既存仕様と未編集原本の保持を変えず、性能改善を主張しない。

## 161. 行操作とセル編集の履歴を参照表で確認（2026-12-03・GitHub Issue #693）

- EDIT-01/03・UNDO-01・KEEP-01・ADR0024/0027・QLT-008/012/013。RowOrder単体の既存参照試験と分け、Documentの行挿入/削除/セル編集を混ぜた履歴を独立したVec表と比較した。製品不具合は今回の範囲で見つからず、回帰試験だけを追加した。
- 初期3行2列（日本語を含む固有値）、行数1〜9、固定64種それぞれ24操作。期待値は表へのinsert/remove/文字列代入のみで作り、製品の履歴を参照しない。実値は現在の行IDとoverlayを原本値に重ねて取得。毎手、全Undo、全Redoの4,608状態照合に加え、12手Undoから新しい編集をしてRedoを拒否し値が不変であることも64種で確認。合計4,736回の表状態照合と64回のRedo拒否確認を1試験内で行う。
- `cargo test -p nene-ledger-application mixed_row_edits_match` はLinuxで1件成功。同じWindows target test exeをWindows上で実行して1件成功。application all-target clippyは両ターゲット成功、fmt-check/conformance551ファイルと差分空白も成功。
- 試行: 初期4,608状態とRedo分岐追加はいずれもLinux成功。永続化のlintで深い入れ子・unreachableマクロ・複雑度を検出し、セル読取/一つの操作/1ケース/Redo分岐を分離した。抑制を追加せず、整理後LinuxとWindowsで再確認した。
- 限界: 選択位置は試験内で設定し、GUI操作や保存I/Oは対象外。列操作・全行削除・巨大表・全操作列を網羅したとはしない。製品コード/依存/schema/unsafe/#[expect]変更なし、FEATURES状態値据置。試験追加なので独立レビューは追加せず参照値の独立性を自己確認した。

## 162. 見出しを跨ぐ行削除を一手で戻す（2026-12-03・GitHub Issue #695）

- EDIT-03・UNDO-01・KEEP-01・ADR0027決定2・ADR0034・QLT-012/013。変更前14de958で前書き1行/見出し2行/本文2行の表示本体を全選択して行削除→Undo1回を行うと、前書きだけ戻り本文が消えたままになる失敗を再現した。古い実装は見出し前後を別々の履歴へ積んでおり、「1回の操作はUndoの1手」の正本仕様に反していた。
- 複数区間だけ既存EditStep::Batchへ束ね、単一区間のrecord_rowsは維持。削除は後ろから、Undoは既存Batchの逆順、Redoは元順を使う。全要素が行削除であるBatchだけ合計行数を通知し、最小位置から表示を読み直す。行移動のRemoved+Inserted、貼付け・列操作・Patchは既存の受取処理を維持する。見出しそのものと行IDの編集差分を削除しない。
- 新規 `deleting_across_header_rows`3件で一回Undo/Redo、見出し1〜3行、編集済み前書き/本文/追加行の保持、削除Undoの次が直前セル編集へ戻ること、新編集でRedo破棄を確認。既存 `mixed_row_edits_match`（4,736状態）、`one_undo_takes_back_a_paste`、`dragging_a_selected_row_number`、`removing_rows_keeps`各1件も成功。Linux/Windowsとも計7件。Windows target test exeをWindows上で実行した。
- application all-target clippy、Windows lint、fmt-check、conformance551ファイル、差分空白成功。独立読取レビューで履歴の順序・差分保持・既存Batchの分岐・保存後の構造履歴判定を確認し、修正必須事項なし。最後の追加試験以外の成功結果は実装不変のため再利用した。
- 試行: 初回の再現試験は意図した失敗、修正後は成功。行移動フィルタdragging_rowは0件だったため証拠とせず正しい試験名で再実行し成功。GUIや保存I/Oの新しい実機試験は今回実施していない。
- 依存/schema/unsafe/#[expect]追加なし。既存仕様への復帰であり、見出しを削除する機能は追加しない。FEATURES状態値とM2判断は据置。

## 163. 見出しを跨ぐ行移動と複製（2026-12-03・GitHub Issue #697）

- EDIT-03・UNDO-01・KEEP-01・ADR0027/0034・QLT-012/013。変更前f72e38cで前書き1行/見出し2行/本文2行の前書き＋本文先頭を行番号ドラッグすると、原本行IDの期待順 `[1,2,4,0,3]` に対し `[2,0,1,3,4]` になり見出しを分断した。複製は要求された2行を読むと本文が不足して何も足さず、期待7行に対して5行のままだった。いずれも単体試験で失敗を再現。
- 削除と移動が同じ `remove_body_rows` を通り、固定見出しを残す。複数区間の本体順を保って移し、削除群＋挿入を既存Batchの一手にする。コピーと複製の読取要求を同じ物理範囲へ揃え、複製対象の本体数とは区別する。複製のcut判定は全対象範囲から見出しだけ除く。複数選択の隙間を含める従来の行複製仕様は維持。
- 新規 `rows_across_headers`5件で実際のPoint/Drag/Release意図列、見出し1〜3行・7原本行の全有効移動元/先130条件を独立した配列と照合、Undo/Redo、編集原行と追加行、切り詰めた本文の拒否と見出し/範囲外cutの許容を確認。既存 `deleting_across_header_rows`3、`duplicating_rows_adds`1、`dragging_a_selected_row_number`1、`copying_across_a_header`2、`mixed_row_edits_match`1を含むLinux/Windows各13件成功。Windows target test exeはWindows上で実行。
- `cargo clippy -p nene-ledger-application --all-targets --locked -- -D warnings`、`make lint-windows fmt-check conformance`（551ファイル）、差分空白成功。独立読取レビューで履歴順・共有削除/コピーの同値性・複数選択cut判定に修正必須なし。FEATURES状態は据置、schema/依存/unsafe/`#[expect]`追加なし。
- 試験準備時、ドラッグの中央丸めで無変更位置へ落としていた試行は再現証拠から除外し、1px下の移動先で再現した。CellRowの型違い、過剰ネスト/複雑度/引数数は試験側を訂正。複製Undo後の単調採番カウンタは戻らないため、RowOrder全体の内部比較を行ID順と編集値の比較に訂正した。GUI・保存I/Oの新しい実機試験、全入力/全行操作の網羅やM2完了は主張しない。

## 164. 列構造変更と履歴の参照表照合（2026-12-03・GitHub Issue #699）

- EDIT-03・UNDO-01・KEEP-01・QLT-012/013。`mixed_column_edits_match_a_reference_through_undo_and_redo` を追加。3行×2列の固有値（日本語を含む）から始め、固定64seedごとに32操作の列挿入・削除・移動・セル編集を行う。列数は1〜9、単列移動は先頭または末尾へ。原本列と追加列の値を独立した `Vec<Vec<String>>` の挿入・削除・移動・代入と比較する。
- 各操作後2,048状態、全Undo2,048状態、全Redo2,048状態、16手戻して新編集した直後とRedo拒否後128状態の計6,272状態を照合。新編集後のRedo拒否は64回。Document側は列IDと編集差分＋原本から値を取り、モデルは列ID/ColumnOrder/EditHistoryを使わない。各手の前には原本を現在列順へ読み直す実経路も通す。
- Linux/Windowsで上記1試験ずつ成功。Windows target test exeをWindows上で実行。application all-target clippy、`make lint-windows fmt-check conformance`（551ファイル）、差分空白成功。今回の条件では製品不具合は見つからず、製品動作を変更せず回帰試験だけを追加した。FEATURES状態値、schema/依存/unsafe/`#[expect]`は変更なし。
- 全列削除、短い行の欠落セル、見出し編集、GUI、保存I/O、全操作列/全入力の網羅はこの試験では確認していない。行履歴の第161節とは対象軸が異なる。試験のみの追加なので追加の独立レビューと無関係な回帰試験は行わない。

## 165. 列の手動幅を同一性へ結び付ける（2026-12-03・GitHub Issue #701）

- VIEW-02・EDIT-03・UNDO-01・ADR0024/0027・QLT-012/013。変更前dbbe3d5で列幅を40px→80pxへ調整して見出しをファイル末尾へドラッグすると、幅が40pxへ戻る失敗をPoint/Drag/Releaseの単体意図列で再現した。旧試験は表示順だけの入替を確認していた。
- 手動幅とドラッグ中の列を既存ColumnIdへ結び付け、位置によるシフト・削除をなくした。配置時にColumnOrder::position_ofで現在位置へ写し、削除中の列は表示しない。移動後の再調整もUndo/Redoで古い幅へ戻さない。保存成功ではwhole再採番直前に残存列とドラッグ中IDをSource(現在位置)へ写し、削除済み幅を捨てる。保存失敗/取消では変えず、ResetWidthsは全解除する。
- core ColumnWidths::resizedは幅適用の唯一の経路のまま、位置と字数のiteratorを受け取る。clampと範囲外無視は不変で、中間の位置mapを作らない。自動幅と手動幅を混ぜず、履歴時点の幅snapshotも追加しない。
- Linux/Windows各19件成功：`a_resized_width`2、`manual_column_width`5、`dragging_a_column_border`1、`only_a_header_border`1、`column_widths_stay`1、`columns_are_removed_with`1、`saving_after_column_changes`1、`mixed_column_edits_match`1、core `column_widths::`6。追加したブロック移動試験だけは先行18件の後に各OSで1件ずつ実行した。最新幅の保持、追加列の削除復元、保存後のAdded ID再利用、保存中Drag/Esc、Cancelled/Locked、複数列・表示順変更後の取消を含む。Windows target test exeはWindows上で実行。
- core/application all-target clippy、Windows lint、fmt-check、conformance551ファイル、差分空白、Windows release build成功。設計レビューで保存中ドラッグの再採番を確認し、実装読取レビューは修正必須なし。impl Trait引数禁止lintは明示genericへ直し、抑制追加なし。
- Windowsの実窓でも列aを調整して末尾へ移し、Undo/Redo/保存を実施。画像の見出し罫線の間隔は、初期 `[46,46,46]`、調整 `[127,46,46]`、移動 `[46,46,127]`、Undo `[127,46,46]`、Redo/保存 `[46,46,127]` px。移動前後の見出しと画像を目視確認し、罫線位置も機械照合した。保存前原本不変、保存後は `b,c,a` と対応する本文2行の値・CRLFが完全一致。
- 機能状態値、schema/依存/unsafe/`#[expect]`は変更なし。全倍率・全入力・手で触る感触や全条件の性能は主張しない。削除済み列の手動幅はUndo用に保存成功またはResetWidthsまで保持する。

## 166. 行列移動の履歴通知（2026-12-03・GitHub Issue #703）

- EDIT-03・UNDO-01・ADR0027・QLT-012/013。変更前44ef2dbのWindows実窓で列移動Undoの通知が「元に戻しました（0セル）」になることを観測し、Document試験で `Some(Undone(0))` 対 `Columns(Undone(1))` の失敗を再現した。
- 行だけ/列だけのBatchで、挿入と削除が同じ正の件数である移動に既存Rows/ColumnsのUndone/Redone通知を使う。見出しを跨ぐ複数の行削除区間も合計し、削除と挿入を二重に数えない。混合Batch・セル変更・片側だけの構造Batchは従来のセル通知を維持。履歴・値・幅・再読込の適用処理は変更しない。
- 自動幅を戻す順序も調査したが不具合ではなかった。幅3/8/15の列移動Undo/Redo試験は変更前から成功し、EditHistory::undo_stepが実行順へ並べ替えたBatchを返すため幅も正しい順序で戻ると確認。順序は修正せず退行試験を残した。
- Linux/Windows各12件成功：`undo_column`3（通知2/自動幅1）、`undo_row_move`1、`deleting_across_header_rows`3、`one_undo_takes_back_a_paste`1、`duplicating_a_column`1、`splitting_a_column_adds`1、`joining_columns_writes`1、`raw_record_splitting_and_trimming`1。貼付けのUndo/Redoは既存の4セル通知を明示照合。Windows target test exeをWindows上で実行。
- application all-target clippy、Windows lint、fmt-check、conformance551ファイル、差分空白、Windows release成功。Windows実窓で列移動→Undo/Redoの画像を目視し「元に戻しました（1列）」「やり直しました（1列）」を確認、原本は不変だった。
- 小さい通知判定の修正なので追加独立レビューと無関係な全件回帰は行っていない。FEATURES状態値、schema/依存/unsafe/`#[expect]`追加なし。全操作列・全入力やM2完了は主張しない。

## 167. TSV生成中の容量上限（2026-12-03・GitHub Issue #705）

- CLIP-01・KEEP-01・ADR0029・QLT-012/013/014。変更前d777204はTSVを全文生成してから4MiB超過を拒否していた。ASCII64MiB/引用符16MiBの実ソースprobeで不要な巨大出力と費用を測り、同一入力の変更後比較をbenchmarks第42節へ記録した。
- TSV生成の唯一の関数へbyte上限を渡し、超過なら部分結果を返さない。HTMLで使っていたchecked加算の追記をbounded_textへ移して共用。原文だけで超過なら引用判定前に拒否し、引用する場合は最大倍化でも収まるなら計数を省き、境界だけ実際の引用符数を確認。確認済みのセルを従来の引用規則で書く。タブ/CRLF/UTF-8/欠落セルも上限へ含める。
- `tsv::`8件（新規exact byte境界と既存乱数2,000表への上限ぴったり/1byte不足追加）、`clipboard_html::`2、`html_copy`4（前のHTML2件と重複）、`a_huge_selection`1、`every_small_cut_overlap`1（3,364条件）、`copying_across_a_header`2をLinux/Windowsで成功。各OSでフィルタ別の延べ18件・固有16試験。Windows target test exeをWindows上で実行。
- application all-target clippy、Windows lint、fmt-check、conformance552ファイル、差分空白、Windows release成功。独立読取レビューでUTF-8/倍化/上限/部分結果/共有HTMLに修正必須なし。naive bytecount・単独range配列・if_not_elseのlintは標準文字列処理と試験側記述を訂正し、依存や抑制を追加せず通した。
- Windows実窓で5MiB編集値を表からコピーし、既存の容量超過通知、事前clipboard保持、欄から読み戻した5,242,880文字の完全一致、原本不変を確認。コピーを許可する上限や欄コピーの仕様は変えていない。
- 最初の引用符入力の時間退行と再確保のメモリ増も測って修正した。詳細はbenchmarks第42節。前段読取/値複製/OS転送の総メモリや全条件の高速化は主張しない。FEATURES状態値、schema/依存/unsafe/`#[expect]`追加なし。Rust内のtsv関数は上限引数とOption返却へ更新し、全呼出しを同じ経路へ揃えた。

## 168. コピー前段で選択外セルを複製しない（2026-12-03・GitHub Issue #707）

- CLIP-01・KEEP-01・ARC-001/012・QLT-012/013/014。変更前ee71a3bでは小さい選択でも読込行の全列をto_strings/overlaidへ複製していた。選択外の32MiB編集値の隣のtinyをコピーする実Document経路で中央値11.33msを測定。変更後との同一入力比較はbenchmarks第43節。
- copied_textは見出しと離れた選択の隙間を除いた行を借用し、選択列の値だけをTSV/HTML生成時に解決する。表示順→表位置→ColumnId→原本セル、編集Text優先・Absent/未編集Addedは空。借用overlaid_cellを従来の所有値経路と共有する。公開tsvは同じ上限付きtsv_cellsへ委譲し、別の整形実装を作らない。セル数分の参照行列も作らない。
- `cargo test -p nene-ledger-application --locked --lib <filter>`：`tsv::`8、`html_copy`4、`projected_copy`2、`copying_`6、`ranges_on_the_same_rows`1、`a_huge_selection`1、`a_cut_row_says`1、`every_small_cut_overlap`1、`cutting_after_a_column_insert`1、`dragging_a_selected_column_header`1、`a_missing_cell_is_written`1。Linux/Windows各27件成功。Windows target test exeをWindows上で実行。
- 新2件は巨大な選択外原本/編集値と、物理列移動＋表示順＋追加行列＋Absent＋短い行を確認。既存試験で見出し跨ぎ、離れた選択、切詰め通知、HTML超過時全拒否、内部ドラッグ、3,364条件のCut/貼付/Undo/Redoを照合した。
- application all-target clippy、Windows lint、fmt-check、conformance552ファイル、差分検査成功。独立読取レビューは修正必須なし。最初のclosure lifetime不足、shadow_unrelated、needless_borrows_for_generic_argsは明示借用期間・変数名・引数を訂正し、抑制を増やさず解決。
- OS転送/GUIを変更していないためGUI/Excel試験は繰り返していない。CutのUndo用原本収集、前段ファイル読取、入力保持はこの最適化に含めない。schema/依存/unsafe/`#[expect]`追加なし。機能状態値とM2範囲は不変。

## 169. Cutの原本収集を選択セルに絞る（2026-12-03・GitHub Issue #709）

- CLIP-01・UNDO-01・KEEP-01・ARC-001/012・QLT-012/013/014。#707後もcut_cellsのarrangedが選択外原本値を複製していた。7064287の実Documentで32MiB原本の隣tinyをCutする経路を計測し、前後比較をbenchmarks第44節に記録。
- Copy/Cutは共通source_cellで現在の表位置→ColumnId→原本を借用し、cleared_cellも共有overlaid_cellを使う。非空の選択セルだけCellChange.beforeとUndo用原本値を所有する。Absent/空値は消去対象外。選択セルの原本が大きく編集値が小さくても、必要な原本値は省略しない。
- `cargo test -p nene-ledger-application --locked --lib <filter>`：`tsv::`8、`html_copy`4、`projected_`4、`copying_`6、`ranges_on_the_same_rows`1、`a_huge_selection`1、`a_cut_row_says`1、`every_small_cut_overlap`1、`cutting_after_a_column_insert`1、`dragging_a_selected_column_header`1、`a_missing_cell_is_written`1。Linux/Windows各29件成功。Windows target test exeをWindows上で実行。
- 新2件は選択外巨大原本値の非保持と、選択された小さい編集値の巨大原本保持・Absent/空値除外。既存の物理列移動＋表示順＋追加行列＋Absent＋短い行の試験にもCutの表示前値と原本値4組の照合を追加。3,364条件のCut/貼付/Undo/Redo、見出しと離れた選択、HTML/内部ドラッグ上限も成功。
- application all-target clippy、Windows lint、fmt-check、conformance552ファイル、差分検査成功。独立読取レビューは必要修正なし。OS転送/GUIは不変で、対象単体試験を両OSで実行し実窓の同じ試験は繰り返さなかった。schema/依存/unsafe/`#[expect]`追加なし。M2範囲と機能状態値は不変。

## 170. 貼付け先の原本を列追加後の同一性で解決する（2026-12-03・GitHub Issue #711）

- CLIP-01・UNDO-01・KEEP-01・ARC-001/012・QLT-012/013/014。既知幅2、原本行 `[original,tiny,hidden]` の右端から `x,hidden` を貼ると、追加前arrangedの原本3列目と追加後Added IDを取り違え、同じ値として追加列への書込を省いていた。4601774の新再現試験でNone対Some(hidden)の失敗を確認。Viewer::finish_pasteは読み込んだ行の幅を先に更新せず渡すため、未表示の幅広行で到達可能。
- pasted_rowsは原本を借用し、追加行は処理中の空CellRowを参照する。列追加後の共通source_cellで原本を解決し、実際の変更セルだけ表示前値/原本値を履歴へ所有化。pasted_cellは原本strを受け、複製/分割/結合側は従来どおり空原本を指定。Absent事前拒否と既存fallbackを維持。追加列へhiddenを書き、元のSource2も保持し、Undo/Redoで両者を分離して復元する。
- Linux/Windowsのapplication対象13filterで延べ33件・固有32件成功。`document::tests::pasting_`8、`document::tests::pasted_values`1、`document::tests::pastes_`2、`one_undo_takes_back_a_paste`1、`ctrl_enter_`8、`duplicating_`6、`moving_and_duplicating_rows_across_headers`1（前filterと重複）、`splitting_a_column_adds`1、`a_split_that_parts`1、`joining_columns_writes`1、`every_small_cut_overlap`1、`cutting_after_a_column_insert`1、`undo_returns_to_the_pasted_corner`1。Windows target test exeをWindows上で実行。
- 新試験は未知幅の追加列と、巨大な対象外原本＋同値貼付no-op＋Undo/Redo。既存試験で行列追加、表示順、Absent拒否、範囲入力、見出しを跨ぐ複製、3,364条件のCut重複貼付を確認。TSV/HTML整形自体は不変のため第168〜169節の成功結果を再利用した。
- application all-target clippy、Windows lint、fmt-check、conformance552ファイル、差分検査成功。独立読取設計/実装レビューに修正必須なし。試験のcognitive_complexity 15/10は共通状態照合helperへ整理し、抑制追加なし。同じ入力の実Document計測はbenchmarks第45節。
- OS転送/GUIは変更せず、対象単体試験を両OSで実行した。前段読取と必要なUndo用原本保持は最適化範囲外。schema/依存/unsafe/`#[expect]`追加なし。M2と機能状態値は据置。

## 171. 未観測の原本末尾を複製・保存・書き出しで保持する（2026-12-03・GitHub Issue #713）

- EDIT-03・SAVE-01/03・KEEP-01/05・UNDO-01・ARC-001/012・QLT-012/013/014。dffd13dの実Documentで、既知2列から読み込んだ3列行を複製すると追加行のSource2がNoneになる失敗を再現。保存も固定のcolumns(shape幅)で全行を再構成し、未読の幅広行の引用付きhiddenと末尾空セルを捨てることをSavePlanのbyte比較で再現した。Exportにも同じ固定列一覧があった。
- private RecordColumnsを保存/Exportで共有。各原本行のraw幅とSource編集幅をColumnOrderへ通し、既知shape幅以上の列集合を使う。必要な位置だけcacheを延長し、返すsliceは要求幅へ戻すので後続短行/Added行へ過去の最大幅を漏らさない。Source番号の直接追加は行わず、削除済み列と移動順を保つ。Exportの文字検査/件数も同じeach_rowを通る。
- paste/行列複製/列分割結合は既存see_sourceで受領した原本幅を認識し、行複製を表示幅で切らない。表示幅を同時に変更して貼付け位置を変えることはしない。独立レビューの指摘を受けSaveもSource編集幅を含め、旧Export試験で落としていた削除対象外のfar編集を保持する期待へ修正した。
- 動的幅でAbsent末尾が復活しないことも実再現した。coreの再構成へ、項目なし=未編集・Some=引用済み値・None=欠落を渡す。中間の欠落は空欄として位置を保ち、末尾欠落は省く。明示した空文字と欠落を混同しない。
- Linux/Windows各61固有試験（延べ62実行）成功。application：`save_planning::`25、`export_planning::`12、`document::tests::pasting_`8、`one_undo_takes_back_a_paste`1、`duplicating_`7（保存の新複製試験1件が重複）、`splitting_a_column_adds`1、`a_split_that_parts`1、`joining_columns_writes`1、`every_small_cut_overlap`1、`deleting_across_header_rows`3。core：`restructured_rows`2。Windows target test exeはWindows上で実行。
- 新9試験は列挿入/削除/移動後の未観測末尾、Document操作→保存byte→Undo/Redo（通常/列挿入後複製、Added貼付と元Source）、短行/追加行の幅、問題文字の位置と件数、原本より右の編集、Absent/空文字を確認。既存の保存/Export乱数参照試験・3,364条件Cutも成功。core/application all-target clippy、Windows lint、fmt、conformance553、差分検査、Windows release成功。設計/実装読取レビューの最終結果は追加修正必須なし。
- Windows実窓で先頭2列・末尾4列の10,002行を開き、左に列を追加して保存。初期2列/保存後3列の画像を確認し、未表示末尾の引用付きhiddenと最後の空セルも含む127,813byteが期待値と完全一致。保存前の原本不変も成功。窓は検証後終了。
- 同一入力の保存処理比較はbenchmarks第46節。試行中の存在しないQuotePolicy名、map_unwrap_or、match_same_armsは実在variant/標準記法へ訂正、抑制追加なし。schema/依存/unsafe/`#[expect]`と機能状態値は不変。全入力・全規模・Windows性能やM2完了は主張しない。

## 172. 列の分割・結合は対象セルを借用する（2026-12-03・GitHub Issue #715）

- EDIT-08・KEEP-01・UNDO-01・ARC-001/012・QLT-012/013/014。変更前15f221cの実Documentで、選択外32MiB原本の隣の小さい列を分割/結合しても全列を複製していた。結合は入力検証の返却値を捨て、さらに全列を再構成していた。同一入力の前後比較はbenchmarks第47節。
- `document::column_input`は入力検証/原本幅観測だけを行い、splitは既存source_cell/overlaid_cellから対象値を借用してSplitterへ渡す。joinはpresent_cellsの借用値を既存joinedへ渡す。列操作後の有効な末尾をarranged_columnsとして既存arranged_rowと共有し、中間欠落=空、末尾欠落=None、Text/Absent優先、Added列の空を保つ。
- 新`projected_join_keeps_moved_missing_empty_added_and_edited_cells`は[S1,A0,S0]の4行で欠落/明示空/Absent/追加/編集の結合値とUndo/Redoを照合。新`projected_split_keeps_unselected_values_and_uses_the_selected_edit`は対象外の巨大原本/差分保持、対象編集値とpreview/実分割/Undo/Redoを照合。
- `cargo test -p nene-ledger-application --locked --lib`の各filter `projected_join` / `projected_split` / `splitting_a_column_adds` / `a_split_that_parts` / `joining_columns_writes` / `duplicating_` / `pasting_` / `a_missing_cell_is_written` / `copying_`：Linuxと実Windows exe各30件成功。分割/結合と、共有arranged_rowの直接呼出し境界を選んだ。旧仕様の見出し/短行と、#713の未知幅複製も含む。
- application all-target clippy、`make lint-windows`、fmt、`make conformance`（553ファイル）、diff成功。最初の新試験の数値型lint2件はusizeを明示して解消、抑制なし。独立読取レビューは追加修正必須なし。GUI/OS転送・保存実装は不変なので実窓を再実行せず、Windows対象exeで今回の経路を確認した。
- 外部計測probeの初回はSplitKindをprivate再exportからimportしてコンパイル失敗、既存公開moduleへ訂正。新試験を最初にprojected_で選ぶと既存Copy/Cut4件も入ったため、最終filterではjoin/splitを明示した。仕様/依存/schema/機能状態/`#[expect]`変更なし。

## 173. 列複製は選択元のセルだけを借用する（2026-12-03・GitHub Issue #717）

- EDIT-03・KEEP-01・UNDO-01・ARC-001/012・QLT-012/013/014。変更前5b052f6の実Documentで、対象外32MiB原本の隣の小さい列を複製する初回5回中央値25,794,300nsを観測。duplicate_columnsは選択元を取り出す前に全列overlaidを複製していた。同一入力の最終比較はbenchmarks第48節。
- 複製先は選択元の右に追加するので元の列位置/IDは不変。追加後に既存source_cell/overlaid_cellで選択元だけを借用し、pasted_cellで必要な書込値を生成する。原本幅観測、入力検証、見出し、追加先ID、履歴の束は同じ経路。
- 新`projected_duplicate_columns_keeps_ids_added_rows_and_missing_values`は[S1,A0,S0]の選択列を複製し、Added行/列、編集/Absent/空/短行/未知幅とUndo/Redoを明示出力で照合。新`projected_duplicate_columns_keeps_large_unselected_values`は対象外の巨大原本/編集値保持と小さい選択列の複製を照合。
- `cargo test -p nene-ledger-application --locked --lib`の各filter `projected_duplicate_columns` / `duplicating_` / `projected_split` / `projected_join`：Linuxと実Windows exe各11件成功。application all-target clippy、`make lint-windows`、fmt、`make conformance`（553ファイル）、diff成功。既存列複製の見出し/編集値、#713の未知幅、#715の追加/欠落境界も確認。
- productionの局所変更は自己レビューし、独立レビューを一律には追加しない。GUI/OS転送/保存実装は不変なので実窓は再実行しない。外部probeは出力/元の値/一手Undo/Redoを全試行でassert。コンパイル/試験失敗なし。仕様/依存/schema/機能状態/`#[expect]`変更なし。

## 174. 列構造変更後も追加短行の末尾欠落を保つ（2026-12-03・GitHub Issue #719）

- SAVE-01/03・KEEP-05・UNDO-01・ARC-001/012・QLT-012/013。変更前1fe65b7、原本a,b,cと追加行Source0=new/Source1,2Absentに先頭列を挿入すると、Saveが期待`,new\n`に対し`,new,,\n`を出し、欠落末尾を空セルとして復活させる失敗を再現。実Documentの生の行編集による分割はこのAbsentを記録するため、通常操作から到達する。
- `record_columns::added_cells`をSave/Exportで共有。Text（空を含む）優先、Absentは欠落、未編集Sourceが原本IDでsource_end以後なら欠落、その他は空。末尾欠落だけ除き、中間欠落は位置を保つ空にする。Added列をSourceの境界で切らない。Saveは残存幅で単独空/全欠落を既存written_cell_checkedへ渡し、引用不能・取消を従来のエラーとして返す。
- 新`a_split_added_row_stays_short_after_column_changes`は先頭/末尾列挿入、Added末尾Absent、列削除による全欠落、列移動、末尾明示空の6条件で期待byteとSave/Export双方を照合。既存`raw_record_split_saves_short_and_empty_rows_without_padding`へDocumentの行分割→列挿入→保存byte→Undo/Redo→全Undoを追加し、通常操作での到達を確認。
- `cargo test -p nene-ledger-application --locked --lib`のfilter `save_planning::` / `export_planning::` / `raw_record_` / `duplicating_` / `a_source_edit_beyond`：Linuxと実Windows exe各56固有試験/延べ58実行成功。重複はSavePlanning内の複製とSource編集幅の2件。既存の幅広原本後の追加行、取消、引用不能も含む。application all-target clippy、`make lint-windows`、fmt、`make conformance`（553ファイル）、diff成功。
- 独立読取レビューは設計時のsource_endの意味/全欠落の扱いを反映後、修正必須なし。意図的な旧失敗再現以外、新たなコンパイル/試験失敗なし。UI/OSファイル置換の実装は不変なのでGUIを再実行せず、WindowsでDocument/計画生成の対象exeを実行。仕様/依存/schema/機能状態/`#[expect]`変更なし。

## 175. 追加短行の表示幅も列操作後の位置で求める（2026-12-03・GitHub Issue #721）

- KEEP-05・EDIT-01/03・UNDO-01・ARC-001/012・QLT-012/013。変更前aa8a604で、実Documentの生の行a,b,cをa,bとxへ分割→短行の末尾右へ列挿入→showで再読すると、追加した空列をdetail_contentがMissingと返す失敗を再現（期待Value空文字）。showのAdded行で原本幅を表位置の幅として使っていた。
- showのAdded分岐は既存added_cells/table_idsの投影から表示幅を求める。表示用原本はその幅の空CellRowとし、編集値を焼き込まず差分層で保持。Save/Exportと違う幅計算を作らない。Source行の処理は不変。
- 新`raw_record_split_added_empty_column_is_present_after_rereading`は分割/追加→show→詳細の空値→編集→Undo→列追加Undo/Redoを確認。新`raw_record_split_added_width_follows_moved_column_ids`は追加列を先頭へ移動し、幅2、空/x/Absentの詳細、表示用原本が空のままであることを照合。
- `cargo test -p nene-ledger-application --locked --lib`のfilter `raw_record_` / `duplicating_` / `pasting_` / `projected_` / `a_missing_cell_is_written` / `removing_rows_keeps`：Linuxと実Windows exe各42件成功。application all-target clippy、`make lint-windows`、fmt、`make conformance`（553ファイル）、diff成功。生の行/追加行を読み直す直接境界を選んだ。
- 初回拡張試験はConfirmが次行へ移る既存仕様を考慮せず別行の空値とnewを比較して失敗した。対象位置へ戻して照合する試験の訂正で解消、製品のカーソル動作は変更しない。局所変更は自己レビュー。描画/OSイベントの実装は不変で、新しい実窓操作は行わずWindowsのDocument対象exeで確認した。仕様/依存/schema/機能状態/`#[expect]`変更なし。

## 176. 編集した空行をCR行の直後へ移動する（2026-12-03・GitHub Issue #723）

- SAVE-01・KEEP-02/03/05・QLT-012/013。原本a CR / b LF / 空行LFの最後の空行を先頭行の直後へ移動する。未編集はkeep_apart、編集ありは通常編集の引用を通る別の分岐が、同じ3行を保持することを確認した。今回、新たな製品不具合はなくproduction変更なし。
- 新`an_edited_blank_row_moved_after_cr_stays_a_separate_record`は無編集/空文字/x/comma/quote/セル内LFの6条件で、期待保存byte列と再読3レコードを照合。通常Doubled CSVが対象。Plain/Backslashの空行表現の制約はADR0024で既に明記されたもので、今回仕様を変更しない。
- `cargo test -p nene-ledger-application --locked --lib`のfilter `an_edited_blank_row_moved` / `an_empty_row_after_a_carriage` / `rows_added_after_an_unterminated` / `cells_beyond_a_short_row`：Linux/実Windows exe各4件成功。application all-target clippy、fmt、`make conformance`（553ファイル）、diff成功。最初の新テストコメントのdoc_markdown1件を規約どおりに直し、抑制なしで解消。
- 変更は試験と文書だけ。Windows UI lintや実窓操作は行わず、今回の新しいapplication試験をWindowsで実行した。仕様/依存/schema/機能状態/`#[expect]`変更なし。混在終端のすべての操作や引用不能方言まで保証する結果ではない。

## 177. 追加行の投影の幅探索と割当てを減らす（2026-12-03・GitHub Issue #725）

- SAVE-01・KEEP-05・ARC-001/012・QLT-012/013/014。`record_columns::added_cells`の正典経路を維持し、未編集Sourceだけで必要になる末尾境界を遅延計算する。結果のベクトルを一つにし、最後の存在セルの次位置を記録して末尾欠落を除く。Text空文字/未編集Addedは存在、中間欠落は位置を保持し、Save/Export/Document表示の意味は不変。
- 新`unedited_source_cells_keep_the_short_row_boundary_after_moving_columns`は未編集Source/文字列/末尾Absentの短行と、列移動/Added/範囲外未編集Sourceの組合せを照合。既存の列挿入/削除/全欠落/明示空、生の行分割・保存・Undo/Redoも再検証。
- `cargo test -p nene-ledger-application --locked --lib`のfilter `record_columns::` / `save_planning::` / `export_planning::` / `raw_record_` / `duplicating_`：Linux/実Windows exe各60固有試験、延べ61実行成功（SavePlanning内の複製1件が重複）。application all-target clippy、`make lint-windows`、fmt、`make conformance`（553ファイル）、diff成功。独立読取レビュー必須修正なし、指摘された遅延計算境界を新試験で明示。
- 性能の対象・値・限界はbenchmarks第49節。初回計測器は合法な0byte原本コピーも拒否して失敗し、計測器を訂正した。製品試験の失敗ではない。UI/OS置換不変のためGUIは繰り返さず、Windows対象exeで確認。仕様/依存/schema/機能状態/`#[expect]`変更なし。

## 178. 保存準備の編集一覧と削除済み差分にも取消を伝える（2026-12-03・GitHub Issue #727）

- SAVE-01/03/04・KEEP-05・ARC-001/007/012・QLT-012/013/014。`CellEdits::cells`の順序付き借用走査から行別一覧を作り、`rows_checked`が開始/1024セルごと/終了で停止を確認。旧`rows`も同じ実装へ委譲。部分一覧は返さない。
- `TableChanges::edits_in_table_checked`は削除行/列を除く前に停止を確認し、通常iteratorも同じ経路を使う。文字コード検査/往復注意/問題一覧へ中止を伝達し、全量の行別一覧を作らない。保存前の正規化も欠落と削除済み値の除外前に停止を確認する。値の変換規則は不変。
- Saveの構造変更で全編集を再びBTreeMapへ写す処理とCR境界の全件探索は、既存のRowId昇順一覧の二分探索へ変更。区間外編集を飛ばす前と原本chunk読取前も停止を確認する。区間を逆順へ移動しても原本IDで編集を解決する。
- 新6試験：`row_collection_can_stop_inside_one_wide_row`、`stopping_while_collecting_edits_never_reads_the_source`、`restructured_reversed_rows_find_edits_by_source_identity`、`hidden_edits_can_stop_before_the_first_visible_cell`、`background_checks_stop_while_skipping_deleted_edits`、`normalization_can_stop_in_deleted_or_absent_edits`。既存`a_stopped_sink_stops_the_plan`をlookup0/output禁止へ強化。
- Linux/実Windows各74固有試験成功。coreのcell_edits、applicationのsave_planning/table_changes/raw_record/saved、appのsaving/encoding_snapshot/prepared_editsを直接境界として選んだ。途中の修正に対応した再試験とfilter重複込みでLinux129/Windows126実行。0件filterは件数に含めない。core/application/app all-target clippy、Windowslint、fmt、conformance、diff成功。独立レビューの追加境界指摘を修正後、必須修正なし。
- 初回lintの型複雑度/既定値表記、残存用途があるimportの削除、新テストの深いifを抑制なしで修正。appへの誤った`--lib`指定は試験前のコマンド失敗で、`--bin nene-ledger`に訂正。性能と限界はbenchmarks第50節。UIの同期snapshot cloneは残り、OS保存全体の取消上限を保証しない。実窓を繰り返さずWindows対象exeで確認。仕様/schema/依存/機能状態/`#[expect]`変更なし。

## 179. MSIX構築は専用作業領域と実際のビルド出力を使う（2026-12-03・GitHub Issue #729）

- QLT-012/013・GIT-005・ADR0035。旧tools/msix.shは固定のWindows一時領域を再帰削除し、CARGO_TARGET_DIRを指定してもtarget固定のexeをコピーしていた。以前の検証物を残したまま実行ごとのmktemp領域へ変更し、既存Windows試験ツールと同じcargo metadataのtarget_directoryからexeを取得する。
- `bash -n tools/msix.sh`成功、`make msix-check`は版写像7例と現0.1.0-preview.3→0.1.3.0成功。CARGO_TARGET_DIRを指定した`make msix`を実Windows SDKで2回実行、makepri/makeappxの検査を通過。各実行の領域が異なり、旧固定領域にあったexeのSHA256不変を確認した。
- 両パッケージをZIPとして検査し、17entriesのCRC、同梱exeと実ビルドexe、LICENSE/THIRD-PARTY-NOTICESと原本、全PNGと資源の原本が一致。manifestのLocalTest Identity、x64、版0.1.3.0を確認。exe SHA256は`737fa67cbc97cb5a638062098847c3e2447c250f101cd7bd8b4b17a69f1aa5f1`。パッケージ全体のハッシュは異なり、再現可能ビルドを主張しない。
- 今回は梱包ツールとその出力だけの検証。アプリの全件試験やGUIを繰り返さず、WACK・Store提出・公開・最新候補のインストールは未実行。正式Identityへの切替/ADR0035の受理は別途。仕様/schema/依存/機能状態/`#[expect]`変更なし。

## 180. 現行MSIX layoutの開発用登録とCSV起動（2026-12-03・GitHub Issue #731）

- QLT-013・KEEP-02・ADR0035。第179節の2回目のlayout（exe SHA256 `737fa67cbc97cb5a638062098847c3e2447c250f101cd7bd8b4b17a69f1aa5f1`、LocalTest/x64/0.1.3.0）を使用。既存のLocalTest登録とLedger processがないこと、開発者モードが有効であることを事前確認。
- `Add-AppxPackage -Register <layout>/AppxManifest.xml`で開発用登録し、`Invoke-CommandInDesktopPackage`で専用UTF-8 CSVを引数に起動。PackageFullName、実行exeの位置、window titleを記録し、1024×640の窓をPrintWindowで撮影した。日本語2行、引用された`a,b`、先頭ゼロのID `001`が詳細欄で保持されることを画像で確認。これは編集/保存の全体試験ではない。
- 対象窓をCloseMainWindowで通常終了し、今回作った登録だけRemove-AppxPackageで解除。再照会で登録/実行processなし、専用CSVのSHA256 `7fa950b24efc0f312dc84145ab5749784c08d65cf604cf10e60b52c095e28894`不変を確認。既存の利用者ファイル/設定を試験入力にしていない。
- 初回の補助スクリプトはheredoc終端の誤りで実行に至らず、修正後の初回登録は`-DisableDevelopmentMode`を誤指定して0x80073CF9で拒否された。開発登録として同フラグを外して成功。製品の不具合とは扱わない。
- WACKの道具は存在するが現プロセスは管理者権限ではなく、WACKは実行していない。署名済みMSIXの通常インストール/更新、正式Identity、Store提出/認定/公開の証拠ではない。今回production/仕様/schema/依存/機能状態/`#[expect]`変更なし。

## 181. WACK補助の失敗伝播と報告の分離（2026-12-03・GitHub Issue #735）

対象は`tools/wack.ps1`。実WACKやStore認定の合格を示す検証ではない（QLT-001/QLT-012/QLT-013）。Windows PowerShellでappcertの呼出し先だけを終了コード9のstubへ差し替え、以前の固定名XMLにPASSを置くと、修正前は古いPASSを表示して終了0となった。

修正はreset/test直後の終了コード検査と、GUID付き報告名への分離。既存XMLは削除しない。PowerShell 5系の直接実行で日本語を正しく読むため、スクリプトと試験をBOM付きUTF-8にした。BOMなしで新試験を直接実行した初回は日本語の誤読による構文エラーとなり、BOM追加後に成功した。

`powershell -NoProfile -ExecutionPolicy Bypass -File tools\wack-test.ps1`をWindowsで実行し5条件成功。reset失敗/test失敗/報告欠落/不正XMLは終了1でPASSを表示せず、正常XMLは終了0でPASSを表示する。各条件で以前の固定名XMLのSHA-256不変を確認し、reset失敗後にtestを実行しないこと、正常時に今回のXMLが独立して残ることも検査した。試験は専用TEMP配下にstubと結果を残し、appcert自体は起動しない。

試験ドライバの最初の再現はUNC作業ディレクトリによるcmdの警告で停止したため、専用のWindows TEMPを作業ディレクトリにして切り分けた。製品のRustコード・機能状態・設定形式・依存・`#[expect]`に変更はない。実WACKの結果XMLの網羅的な解釈や認定の合否は、このstub試験では確認していない。

## 182. MSIX版変換の範囲と不正入力（2026-12-03・GitHub Issue #737）

`tools/msix.sh version`の算術前に正規形と桁数/成分上限を検査し、変換後buildも65535以下に限る。versionモードの引数不足/過多と変換失敗は構築へ進まず終了する。写像そのものはADR0035決定3のまま（QLT-001/QLT-012）。

修正前は`65536.1.0`→`65536.1.99.0`、`0.1.655`→`0.1.65599.0`と範囲外を受理し、`0.1.18446744073709551616`は整数あふれで`0.1.99.0`へ写った。`0.1.0-`も正式版として受理した。先頭ゼロの08を算術へ渡すとエラー後に構築側へ流れ、隔離したコピーではCargo.tomlがないため終了101となった。実パッケージの構築は実行していない。

修正後に`bash -n tools/msix.sh tools/msix-check.sh`と`make msix-check`成功。既存7例に上下限/巨大数/不正形を加えた27例、引数不足/過多2例、現在版`0.1.0-preview.3`→`0.1.3.0`を確認した。patch655のpreview35はbuild65535として受理し、preview36と正式版は拒否。別のCargo呼出し記録stubで、引数不足/過多/patch08/preview08/巨大patch/末尾hyphenの6条件すべて終了1・標準出力空・Cargo未呼出を確認した。

範囲の根拠は[MicrosoftのPackage Identity仕様](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/package-identity-overview)。これはStore提出条件全体の検証ではない。[Store向け版番号要件](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/package-version-numbering?pivots=store-installer-msix)ではmajor非0も必要であり、現在の0.xはローカル試験用。提出版を勝手に変更せず、提出前の判断としてStore手順へ明記した。製品コード/機能状態/設定形式/依存/抑制は不変。


## 183. 保存正規化で未変更値のバッファを保持する（2026-12-03・GitHub Issue #741）

正典の符号化/復号の比較結果を`normalize_saved_value`から返し、`normalize_encoding`は最初に変化が見つかったときだけ結果Stringを作る。先行prefixは既存のUTF-8境界を保つ16KiB区間で取消を確認しながら写す。最終停止確認まで元の値を変更しない。Unicodeの早期return、legacyの変換規則、符号化不能値を触らない扱いは不変（QLT-001/QLT-012/QLT-013/QLT-014、ADR0025）。

新試験は`unchanged_legacy_values_keep_the_original_buffer`（Shift_JIS/EUC-JP/Windows1252）、`changes_after_unchanged_chunks_match_the_full_value`（先頭・UTF-8境界付近・後半の変化）、`cancelling_the_unchanged_prefix_copy_keeps_the_original`。既存の全値正典一致・途中取消・削除済み/Absentの取消試験も成功。

Linux/実Windowsで`nene-ledger`の`saving::`16件と`prepared_edits::`6件、各22固有試験が成功。初回/関数分割/判定再利用後で延べ各66件。最後の変数名変更は同値のためLinux成功結果を再利用、Windowsは最終コードで実行した。対象all-targets clippyは両OS成功、fmt/conformance（553ファイル）/diff成功。独立レビューは初回・最終とも必須修正なし。

初回clippyの過剰な入れ子はprefixコピー関数への分離で直した。分離直後のfmt差分を修正。判定bool追加後のshadow_unrelatedは変数名を分けて修正した。抑制/ゲート緩和はない。最初の計測と再比較除去後の最終計測、変更なし条件のメモリ削減と末尾変化条件の時間増はbenchmarks第51節へ記録した。製品仕様・設定形式・依存・機能状態・`#[expect]`に変更はない。開始時snapshot cloneはこの変更では減らない。

## 184. 列分割の区切り収集を出力上限に合わせる（2026-12-03・GitHub Issue #743）

- EDIT-08・ARC-001・QLT-012/013・ADR0037。Literal/Patternは必要な63区切りで収集を止め、Widthsは全文字位置の配列を作らず必要なUnicode scalar位置まで順に進む。64列目に残りを保つ仕様は不変。
- FindQueryの範囲取得は上限付きの正典へ委譲。全表記を区別する正規表現は畳み込みが恒等なので原文を照合し、それ以外は従来の元範囲対応と重複除去を維持してから上限を適用する。零長一致は引き続き除く。
- Linux/実Windowsで`cargo test --locked -p nene-ledger-core find_query`相当27件と`column_split`相当9件、各36固有試験成功。新規のbounded_spans試験は6条件×10式×6値×通常/regexで上限0/1/2/3/64を確認し、regexは従来のfoldと元範囲変換とも照合。分割は62/63/64/100個、多バイト幅、usize最大幅、零長式を確認。
- Linuxの初回分割7件・追加後8件・検索27件が成功した後、テストのnesting/complexity/shadow lintを修正。変更したbounded_spans1件と分割9件を再実行し、変更のない検索26件を再利用。両ターゲットの対象all-targets clippy、conformance553、diff-check成功。読み取り専用レビューで必須修正なし。
- 同一入力の計測はbenchmarks第52節。表記を畳む条件の全文字対応表、正規表現の一回の探索、最終出力文字列の複製は残る。GUI応答/Windows性能は未計測。仕様/schema/依存/機能状態/`#[expect]`変更なし。

## 185. 分割64列の見本・保存計画・Undo/Redoを照合する（2026-12-03・GitHub Issue #745）

- EDIT-08・KEEP-01・UNDO-01・QLT-012/013・ADR0037。application `document::tests::splitting_sixty_four_columns_preserves_preview_save_and_undo`を追加。既存2〜3列の試験から、64列目に残余を保つ編集境界を直接確認する。
- Literal/Patternは漢100個を`|`でつないだ値、Widthsは漢100文字と幅1を100個。各方法で見本が先頭63個+残り37個に一致し、元列+新64列+右隣001の66列になることを確認。見出しはvalue 1〜64、元列と右隣に差分を書かない。
- 実際のDocument変更からsave_planを組み立て、Copy/Textを適用した全CSVを独立期待文字列と比較。一手Undoで元の2列/空差分/原CSV、Redoで分割後の全CSVに一致。実ファイルIO、GUI操作、人の見えの確認ではない。
- Linux/実Windowsで対象1試験（各3方法）成功。初回Linuxも成功、helperのcomplexityと数値型fallback lintを修正した後に同試験を再実行。両ターゲットのapplication all-targets clippy、fmt、conformance553、diff-check成功。製品コードは不変なので無関係な回帰試験を繰り返さない。
- 新しい製品不具合なし。仕様/schema/依存/機能状態/`#[expect]`変更なし。M2の人による確認は未完了のまま。

## 186. ファイル選択より前に新規作成の入口を出す（2026-12-03・GitHub Issue #747）

- EDIT-15・FR-005・ARC-001/007/011・QLT-012/013・ADR0028。引数なしは空表の上に選択パネル。Windowsは新規/開く、X11は新規と引数案内。`--new`とファイル引数は従来どおり直行。入口の状態・描画・クリック配置はapplication、OS選択は既存ui-win32経路。読込は`prepare_file`を引数起動と共用する。
- WindowsでOpen成功は同じ窓のdocument/reader/index jobを入れ替える。取消/準備失敗は入口を残し、実測字幅を新documentへ継ぐ。入口は文字入力・貼付・保存を遮断し、Enter/Escで新規へ進む。索引報告は入口中も既存refreshで回収する。
- Linuxでapp対象2件とapplication対象3件、実Windowsでapp対象3件とapplication対象3件成功。キーボード、新規のみの環境、100%/200%のクリック位置、入口の入力遮断と解除後編集、未編集close、Windowsの読込失敗/成功と原本不変/字幅保持を確認。画面倍率の試験は配置計算の試験であり、実モニター全倍率の見えを保証しない。
- 実Windowsの専用設定/合成CSVで引数なし入口、Tab/Enter、OS選択取消、Escから001入力と保存を確認。出力はBOM付きUTF-8の`001,,`とCRLF、保存後は未保存印なし。別起動で入口Openから日本語CSVを同PID/HWNDへ読み、元bytes不変を確認。125%で1280×800と500×350の画面を確認。最終版の`--new`とファイル引数でも入口を挟まずそれぞれ空表/日本語CSVへ進むことを実窓で確認。最終索引表示修正後は入口/小窓を再確認し、読込/保存の不変な経路の結果を再利用。
- Xvfbで1024×640と400×260の入口、新規のみの案内、Enterによる解除を確認。試験用プロセスだけを終了。X11 IME、人の手応え、各実モニター倍率は未確認。機能状態は実装済みを維持する。
- 初回試験は入口の空表view未準備を検出し、既存read_windowで修正。独立レビューの指摘で解除後refreshと字幅引継ぎを追加し、再レビューで必須修正なし。追加refresh試験の重複判定はcomplexity lintに従って整理した。GUI補助のOSダイアログ操作は初回に主窓へ送ってしまい保存できず、所有ダイアログを対象にして成功。X11窓探索もPID/名前の取得失敗とroot誤選択を経て、専用Xサーバの子窓を特定した結果だけを採用した。
- 両ターゲットの対象all-targets clippy、fmt、conformance555、diff-check成功。最後の試験内の重複assert削除はLinuxで再実行し、Windowsは同一製品コードでより強いassertを含む成功結果を再利用。
- 仕様の追加・設定schema・依存・`#[expect]`変更なし。人のIME確認は本変更で代替しない。

## 187. X11 で XIM サーバ経由の日本語入力を受ける（2026-12-07・GitHub Issue #749）

- EDIT-11・FR-020・ARC-011/013・RS-015・QLT-012/013・ADR0026（決定 4 と実装補足）。ui-x11 に XIM のクライアントを足した。伝言の読み書き・段の進み方・確定前の文字列の重ね方は X を呼ばない部品で、`cargo test --locked -p nene-ledger-ui-x11` は 72 件成功（うち `xim_` で 28 件）。adapters-x11 のロケールの選び方 1 件、application の `the_composition_area_is_the_editing_cell`（打ち始めるセルを足した）成功。
- 実サーバでの確認：専用の Xvfb（1280×800）と専用の HOME で fcitx5 5.0.14 ＋ mozc 2.26 を一般利用者として立て（mozc_server は root では起動せず、fcitx5 が入力文脈の作成で待ち続けた。初回はこれをこちらの伝言の誤りと取り違えた）、xdotool で打った。原本は `id,name,memo` と 2 行の合成 CSV（CRLF）。
  - A（fcitx5 の既定・サーバが確定前の文字列を描く）：Ctrl+Space → `nihongo` → Space → Enter。サーバの窓がカーソルのセルの左下に出て、確定で「日本語」が編集の欄に入った。保存したファイルは `2,日本語,y`（`e697a5 e69cac e8aa9e`）で、ほかのバイトは元のまま。
  - B（`UseOnTheSpot=True`・こちらがセルの中に描く）：同じ操作で、セルの中に「にほんご」が下線つきで出て、変換で「日本語」に替わり、候補の窓はセルの左下。保存したバイト列は A と同じ（SHA-256 の頭 `e1b5736896b7fb23`）。
  - C（IME を切ったまま）：`abc` → Enter → 上 → Ctrl+C → 右 → Ctrl+V。サーバが返したキーで従来どおり動き、`abc,abc,x`。
  - D（サーバを途中で終了）：fcitx5 を終了した後に `xyz` → Enter。転送をやめて従来の経路に戻り、`abc,abc,xyz`。アプリは落ちない。
  - E（サーバの居ない画面で起動）：`solo` → Enter → 保存で `solo,alpha,x`。
  - F（つなぎ直し）：サーバの居ない画面で起動し、後から fcitx5 を立てて `nihongo` を変換・確定。続けて fcitx5 を終了して立て直し、隣のセルで `kanji` を変換・確定。保存したファイルは `日本語,感じ,x`（`e697a5e69cace8aa9e 2c e6849fe38198`）。
- 途中で見つけて直したこと：長い伝言を置く属性は伝言ごとに名前を替える形にした。編集していないときは打っている所を知らせられず、サーバの窓が窓の左下に出た（application に `typing_area` を足して、カーソルのセルを知らせる）。
- 独立レビュー（読み取りだけ・同じモデルの別の席）の指摘と対応。直したもの：(1) `COMPOUND_TEXT` しか話さないサーバでは、日本語の確定を読めずに打鍵が黙って消える → `UTF8_STRING` だけを交渉し、話さないサーバとはつながない（表の要らない範囲だけを読む実装は外した）。(2) つながりを捨てた後もサーバの窓の `ConfigureNotify` が届き、こちらの窓の大きさと取り違える → 自分の窓の知らせだけを見る・サーバの窓の知らせを外す。(3) サーバを起動の時にしか探さない → root の `XIM_SERVERS` の変化でつなぎ直す（場面 F）。(4) キーボードの掴みの `FocusOut` で確定前の文字列を消していた → 掴みの知らせは数えない。焦点が去ったらこちらの写しも消す。(5) カーソルの動きの求めを無視していた → 向きと位置に従う。(6) 終わりの来ない続きの伝言を溜め続ける → 1 MiB で捨てる。試験も足した（1 つの塊に 2 つの伝言・カーソルの動き・上限）。直していないもの：切り替えのキーの登録・`XIM_RESET_IC`・答えないサーバの見切り・`XMODIFIERS`（ADR 0026 の実装補足に書いた）。
- 指摘を直した後のビルドで A〜F をやり直し、保存したバイト列は 6 場面とも同じ。
- `make lint`・`make lint-windows`・`make conformance`（572 ファイル）・`make doc-check` 成功。テストの数値リテラルの型注釈と変数の重なりは clippy の指摘に従って直した。抑制・ゲートの緩和・依存の追加は無い。
- 確かめていないこと：人の手で打つ手応え（WSLg を含む）・fcitx5 ＋ mozc 以外のサーバ（ibus・uim など）・`UTF8_STRING` を話さないサーバ（つながないことは状態の試験だけで、実サーバでは見ていない）・掴みの焦点とカーソルの動き（試験だけ）・長い文の変換や再変換・高い負荷での取りこぼし。Windows の経路は変えていない（`Session` に足した `typing_area` は Windows では呼ばない）。機能の状態は `実装済み`。

## 188. `rustix` の勧告で落ちた依存の検査を直す（2026-12-07・GitHub Issue #753）

- ARC-013・QLT-011・CNF-013。main `386ffdb` で `make deny` が advisories で失敗した。`x11rb` が連れてくる `rustix` 1.1.5 への RUSTSEC-2026-0486（拡張属性の関数が長さ 0 のバッファで未書き込みのバイトを初期化済みと印す）。本製品はその関数を呼んでいない（直接の利用は無く、`x11rb` の接続だけ）。
- `cargo update -p rustix` で 1.1.6 へ。`Cargo.lock` の差分は版と checksum の 2 行だけ。マニフェスト・`deny.toml`・免除（`ignore`）は変えていない。
- `make deny` は 4 項目とも ok。`cargo build --locked`、ui-x11 の 72 件と adapters-x11 の 6 件成功。Xvfb ＋ fcitx5 ＋ mozc の 5 場面（第 187 節の A〜E）をやり直し、保存したバイト列は同じ。
- 気づいた経緯：必須 check（`make ci`）は Git の規約と空白の検査で、`make deny` を含まない。別の作業（GitHub Issue #752）で手元の `make deny` を打って見つけた。勧告は時間で増えるので、PR の差分だけでは見つからない。
- 確かめていないこと：Windows の組み立てと試験（`cargo tree --target x86_64-pc-windows-gnu -p nene-ledger -i rustix` が空で、Windows の製品の依存の木に `rustix` は入らないので走らせていない）。

## 189. 比較の方法の規則を core に置く（2026-12-07・GitHub Issue #757）

- SORT-02・03・FR-003/009・ARC-001/003/011・QLT-008/012・RS-002/004・ADR0040（決定 3〜6 と実装補足）。M3 の準備で、画面にはつないでいない。core に `comparison`・`sort_key`・`sort_direction`・`date_order`・`date_time`・`date_reading`・`natural_order` の 7 ファイルと `Decimal::total_cmp` を足した。`no_std` のまま・依存の追加なし。
- `cargo test --locked -p nene-ledger-core` は 285 件成功（269 → 285）。足した試験：比較の方法ごとの並び・読めない値は昇順でも降順でも末尾で元の順・日付として読む形と読まない形（暦に無い日付・2 桁の年・和暦・全角・時差）・年が後ろの形は選んだ並びだけ・自然順（`第2章` < `第10章`・60 桁の数字の続き）・10 進の全順序。
- 全順序の確かめ：種を固定した乱数で、でたらめな字・数に見える値・日付に見える値・「セルが無い」を混ぜた 60 個を作り、7 つの方法（日付は 3 つの並び）× 2 つの向きで、すべての 3 つ組（216,000 組）が反射・向きの入れ替え・推移を満たす（`every_method_is_a_total_preorder_on_random_cells`）。同じ 60 個のうち、数として読めるのは 10 個以上・日付は 5 個以上あることを別の試験で固定した（空回りしていない）。
- ゲートが効くことの確かめ：鍵の数の比較を、桁あふれで答えを出せない今までの `checked_cmp`（答えが無ければ等しい扱い）に差し替えると、上の試験が推移の破れで失敗した。元に戻して成功。`total_cmp` は、`checked_cmp` が答えを出す 15,000 組以上で同じ答え（`the_total_order_agrees_with_the_checked_one`）。
- `make lint`・`make conformance`（579 ファイル）・`make doc-check`・`cargo fmt --check` 成功。`make test-windows` で Windows のターゲットの core も 285 件成功。試験の入れ子と複雑度の指摘は、表の形と補助の関数に分けて直した。抑制・ゲートの緩和は無い。
- 確かめていないこと：並べ替えそのもの（鍵を取り出す裏の処理・一時ファイルへの退避・スレッドと塊の切り方に依らないこと）・速さ・画面。ADR 0040 に書かれていなかった 7 点を実装補足に書き、3 点を施主に尋ねている。機能の状態は変えていない。

## 190. 並べ替えの鍵をバイト列の大小で比べられる形にする（2026-12-07・GitHub Issue #759）

- SORT-01・02・03・BIG-06・FR-004/009・ARC-001/003・QLT-008/012・ADR0040・ADR0041（決定 2・9 と実装補足）。M3 の準備で、画面にも一時ファイルにもつないでいない。core に `sort_key_bytes`（`encode_sort_key`）を足した。`no_std` のまま・依存の追加なし。
- 規則の正本は第 189 節の `SortKey::compare`。符号化したバイト列の辞書順がそれと同じであることを、乱数の 60 個に境目の 31 個（0 のバイトを含む字・書き方だけが違う数・38 桁の数と 10 の -38 乗・頭に 0 の付く数字の続き・全角の数字・時刻つきの日付）を足した 91 個の、すべての 2 つ組 × 7 つの方法 × 2 つの向きで確かめた（`the_byte_order_is_the_key_order`）。鍵を 2 つ続けた形も、4 通りの方法と向きの組で、1 つ目・2 つ目の順に比べた結果と一致（`concatenated_keys_order_by_the_first_then_the_second`）。バイト列の形そのものは 13 例で固定（`the_shapes_are_as_documented`）。
- 初回の実行で 3 つとも成功した。成功が空回りでないことを、符号化を 6 通りに壊して確かめた（どれも 2 つ以上の試験が失敗し、元に戻して成功）：0 のバイトを逃がさない・数の末尾の 0 を落とさない・負の数を反転しない・自然順の桁数を書かない・文字列の終わりの印を 1 バイトにする・読めない値の印も向きで反転する。
- `cargo test --locked -p nene-ledger-core` は 288 件成功（285 → 288）。`make test-windows` で Windows のターゲットの core も 288 件成功。`make lint`・`make conformance`（580 ファイル）・`make doc-check`・`cargo fmt --check` 成功。試験の入れ子と複雑度の指摘は補助の関数と表に直した。抑制・ゲートの緩和は無い。
- 確かめていないこと：鍵の大きさと速さ（1 行あたりの符号化の時間・記憶の上限に何行入るか）・長い文字列の鍵の扱い・実際の連の書き出しと併合。機能の状態は変えていない。

## 191. 複数キーの並べ替えの指定と参照の並べ方（2026-12-07・GitHub Issue #763）

- SORT-01・SORT-03・FR-009・ARC-001/003・QLT-008/012・ADR0040（決定 5・6 と実装補足）。M3 の準備で、画面にも裏の処理にもつないでいない。core に `sort_column`（`SortColumn`）と `sort_spec`（`SortSpec`：`compare`・`encode`・`reference_order`）を足した。`no_std` のまま・依存の追加なし。
- 試験 4 件：キーの無い指定は作れない／1 つ目で等しい行は 2 つ目で、それも等しければ元の順（数の書き方だけが違う `980,000`・`980000`・`¥980,000` は等しい）／キーより短い行の残りは「セルが無い」／乱数の 120 行 × 3 通りの指定（方法と向きを混ぜた 3 キー）で、符号化したバイト列と行の位置で並べた結果が `reference_order` と同じ。
- 初回の実行で 1 件が落ちた。**落ちたのは試験の期待値のほう**で、「1 つ目のキーが読めない行どうしは元の順」と書いていた。実装は、読めない値どうしを等しいとして 2 つ目のキーで比べる。決定 5 の「その中は元の順」と決定 6 のどちらを先に読むかが ADR に書かれていなかったので、実装の読み方（2 つ目のキーで比べる）を仮の決めとして ADR 0040 に書き、施主への問いに足した（問い 4）。
- 成功が空回りでないことを、3 通りに壊して確かめた（どれも 1 件以上が失敗し、元に戻して成功）：1 つ目のキーだけで比べる（3 件失敗）・符号化で向きを見ない（1 件）・どのキーも 1 つ目のセルを読む（2 件）。
- `cargo test --locked -p nene-ledger-core` は 292 件成功（288 → 292）。`make test-windows` で Windows のターゲットの core も 292 件成功。`make lint`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。抑制・ゲートの緩和は無い。
- 確かめていないこと：実際の表（`RowOrder`・書き換えの層）からセルを取り出す所・裏の処理・一時ファイルの経路・大きさと速さ。機能の状態は変えていない。

## 192. 絞り込みの条件の木と、行に当てる規則（2026-12-07・GitHub Issue #765）

- FILT-01・FILT-02・FR-009・ARC-001/003・RS-002/004・QLT-012・ADR0040（決定 8 と実装補足）。M3 の準備で、画面にも裏の処理にもつないでいない。core に `filter`（`Filter`：`matches`・`is_broken`・`columns`）・`filter_condition`（`FilterCondition`：`holds`・`is_broken`）・`filter_test`（`FilterTest`）を足した。`no_std` のまま・依存の追加なし。「含む」と正規表現は既存の `FindQuery` を通す（新しい字の畳み方を書いていない）。
- 試験 9 件：比べる演算が両方を同じ方法で読む（`100,000`・`1.0e5`・`100000.0` は数として等しく、文字列としては等しくない）／日付の範囲と長さの相手／読めない相手の値はどの行にも当たらず `is_broken`／空は空のセルと「セルが無い」／探す問いを通す（`TOKYO 支店`・全角の `ｔｏｋｙｏ` が `tokyo` に当たる・式・読めない式）／すべて・どれか・でないの組み合わせ（見本の 8 行）／「でない」は読めない行を取る・二重の「でない」は元と同じ／中身の無い「すべて」と「どれか」／読めない条件がどこかにあれば木が `is_broken`。
- 初回の実行で 9 件とも成功した。成功が空回りでないことを、7 通りに壊して確かめた（どれも 1 件以上が失敗し、元に戻して成功）：読めないセルを当たりにする（4 件）・長さの相手を文字列の長さで読む（1 件）・空は空のセルだけ（1 件）・以上を「より大きい」に（2 件）・どれかを全部に（2 件）・でないを素通しに（1 件）・範囲の上の端を含まない（1 件）。
- `cargo test --locked -p nene-ledger-core` は 301 件成功（292 → 301）。`make test-windows` で Windows のターゲットの core も 301 件成功。`make lint`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。抑制・ゲートの緩和は無い。
- 書いていて気づいたこと：日付の範囲の終わりを日付だけで書くと、その日の時刻つきの値（`2026/08/31 23:59`）が外れる。今の振る舞いを試験に書いたうえで、施主への問い 6 にした（ADR 0040）。
- 確かめていないこと：実際の表からセルを取り出す所・裏の処理・一意の値の一覧（FILT-01 の件数は列の要約から作る・ADR 0041）・大きな表での速さ（相手の値を行ごとに読み直している。測ってから直す）。機能の状態は変えていない。

## 193. 連の 1 件の形と、連を順に合わせる規則（2026-12-07・GitHub Issue #767）

- SORT-01・BIG-06・FR-004/009・ARC-001/003/007・QLT-008/012・ADR0041（決定 2・9・10 と実装補足）。M3 の準備で、ファイルの読み書きは持たず、画面にも裏の処理にもつないでいない。core に `run_entry`（`RunEntry`：`write`・`read`）と `run_merge`（`RunMerge`）を足した。`no_std` のまま・依存の追加なし。
- 試験 6 件：1 件の順は鍵・等しければ行の位置／書く形（15 バイトの例）／書いた 3 件が 1 件ずつ読み戻り、最後の 1 件をどこで切っても（312 通り）読まない／**乱数の 500 件を 1・2・2・7・64・600 本の連に振り分けても、合わせた結果は全部を並べたものと同じ**（空の連・1 件だけの連を含む。QLT-008 の「切り方に依らない」）／連が無い・空の連だけ／読み出しの失敗は 1 度出て終わる（頭の 1 件での失敗・途中での失敗）。
- 初回は組み立てが通らなかった（`RunMerge` に `Debug` が無い・missing_debug_implementations）。足した後は 6 件とも成功。併合が失敗の後も残りを出し続ける作りだったので、失敗で終わるように直して試験に足した。
- 成功が空回りでないことを 5 通りに壊して確かめた：取り出した連から次を読まない（2 件失敗）・大きいほうから出す（2 件）・失敗の後も続ける（1 件）・行の位置を小さい桁から書く（2 件）。**5 つ目（鍵が足りなくても読む）は落ちなかった**。調べると、鍵が足りなければその後ろの行の位置も必ず足りず、結局 `None` になる（振る舞いが同じ壊し方だった）。試験の穴ではない。
- `cargo test --locked -p nene-ledger-core` は 307 件成功（301 → 307）。`make test-windows` で Windows のターゲットの core も 307 件成功。`make lint`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。clippy の指摘 2 件（似た名前・要らない `vec!`）は名前と配列に直した。抑制・ゲートの緩和は無い。
- 確かめていないこと：一時ファイルの読み書き・空きの確認・消し方（store）・壊れたファイルへの備え・大きさと速さ・1 度に開く連の数。機能の状態は変えていない。

## 194. 等しい値をまとめて数える規則と、上位の選び方（2026-12-07・GitHub Issue #769）

- STAT-01・STAT-02・FILT-01・BIG-06・FR-009/012・ARC-001/003・QLT-008/012・ADR0041（決定 3・9 と実装補足）。M3 の準備で、ファイルの読み書きは持たず、画面にも裏の処理にもつないでいない。core に `run_group`（`RunGroup`）・`run_groups`（`RunGroups`）・`top_groups`（`TopGroups`）を足した。`no_std` のまま・依存の追加なし。
- 試験 7 件：等しい鍵が 1 つのまとまりになり、件数と最初の行の位置が付く／何も無ければ何も出ない／読み出しの失敗で、数えかけのまとまりを出さずに終わる／**値 10 個（空・0 のバイトを含む値・`東京` と `東京都`）を文字列の鍵にして 1・2・3・10・25 本の連に分け、併合してまとめた結果が、素朴な数え方（`BTreeMap`）と同じ**（鍵の符号化 → 連 → 併合 → まとめを通した確かめ）／上位は件数の多い順・同じ件数は鍵の小さい順で、種類の数と行の数は全部を数える／渡す順を変えても同じ（上限 0・1・3・4・6・9）／最初の行の位置が残る。
- 初回は試験 6 件が通り、clippy が 4 件を指した（入れ子の深さ・型の複雑さ・`Iterator::count` と同じ名前の関数・要らない `Result`）。関数を分け、型に名前を付け、名前を変えて直した。途中で試験の補助を読みにくい形にしてしまったので、書き直した。
- 成功が空回りでないことを 6 通りに壊して確かめた（どれも 1 件以上が失敗し、元に戻して成功）：件数を足さない・最後のまとまりを出さない・最初の行の位置を最後の行にする・上位を 1 つ少なく残す・件数が同じなら鍵の大きいほうを残す・行の数を種類の数で数える。
- `cargo test --locked -p nene-ledger-core` は 314 件成功（307 → 314）。`make test-windows` で Windows のターゲットの core も 314 件成功。`make lint`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。抑制・ゲートの緩和は無い。
- 確かめていないこと：一時ファイルの読み書き・種類が多い列での記憶と速さ・中央値と分位点（決定 4。分位点の定義は決めていない）。機能の状態は変えていない。

## 195. M3 の準備の独立レビューと、指摘の修正（2026-12-07・GitHub Issue #772）

- 第 189〜194 節の core のコード（比較の規則・鍵の符号化・複数キー・絞り込みの木・連と併合・頻度）を、別のセッションに先入観なしで読ませ、別プロジェクトの probe で反例を探させた（調査だけ・リポジトリは変えさせていない）。
- **順序を誤らせる不具合は見つからなかった。** レビュー側が確かめたこと：鍵のバイト列の辞書順と `SortKey::compare` が、数 5,043 個（仮数の端・`i128` の両端・scale 0〜1000 と `u32::MAX`）・文字列と自然順の総当たり（7 字の字母 4 組・長さ 0〜4・各 2,801 個）・乱数と長い値 1,536 個（6 万 5 千桁を超える数字の続きを含む）・日付 324 個の全部の 2 つ組・両方の向きで一致し、片方がもう片方の頭になる組も無い。複数キーは 300 通りの指定 × 60 行の全組（108 万組）で一致。`Decimal::total_cmp` は別に書いた文字列の参照と全組で一致。`read_date` は 42 個の形（うるう年・月の日数・年の端・時刻の端）で文書どおり。併合と頻度の失敗時の振る舞いと `TopGroups` の上限 0 も確かめた。
- 指摘と対応（core）：
  - 深い条件の木でスタックがあふれる（`Not` を 10 万重ねた木の `clone` が abort）→ 上限 `Filter::MAX_DEPTH`（64）と、再帰しない `is_shallow` を足した。20 万重ねた木に呼んでも答えが返る試験を足した。木を組み立てる入口での強制は、読み戻す経路（FILT-04）を作るときに置く。
  - 試験の境界値 `0.000…01`（39 桁）は `read_number` が読めない値だった（10 の -38 乗の端を通していなかった）→ 37 桁の小数と `1e-38`・`1e-37` に替えた。
  - 長さの条件の相手が全角の数字を読まず、Unicode の空白を全部落としていた → 数と同じ読み方にした。
  - 始まりと終わりが逆の範囲が、どの行にも当たらないのに知らせる手が無かった → `is_reversed` を足した。
  - 文書の前提を書き足した（鍵のバイト列は同じ種類どうしで比べる・`TopGroups::add` は同じ鍵を 1 度だけ・`RunGroups` は並んだ入力・`RunEntry::read` の `None` は壊れた長さでも返る）。
- 直さずに残したこと：`read_number` は頭の `0` も桁に数えるので、同じ値でも `1e-38` は読め、`0.` で始める 39 桁の書き方は読めない（既存の振る舞いで集計にも効く。GitHub Issue #774）。絞り込みは相手の値を行ごとに読み直している（裏の処理につなぐ前に直す）。
- 直した所を 3 通りに壊して確かめた（どれも 1 件が失敗し、元に戻して成功）：深さの上限を 1 つ甘くする・長さの相手に小数を許す・逆の範囲を見ない。
- `cargo test --locked -p nene-ledger-core` は 316 件成功（314 → 316）。`make test-windows` で Windows のターゲットの core も 316 件成功。`make lint`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。clippy が `mem::forget`（試験で深い木を捨てずに置く書き方）を拒んだので、木を外側から 1 枚ずつ剥がす形に直した。抑制・ゲートの緩和は無い。
- 確かめていないこと：Windows の実機（主スレッドのスタックは 1 MB）と debug ビルドで、深さ 64 の木が余裕をもって通るかの実測。レビューは `FindQuery` の中を見ていない。

## 196. 表示言語の土台（言語・希望・語・文言の表）（2026-12-07・GitHub Issue #776）

- LANG-01・LANG-02・FR-034・ARC-001/003・RS-002・CNF-012・QLT-012・ADR0011（決定 1〜4 と実装補足）。M1 に残っている 6 言語の画面の 1 歩目。core に `language`・`language_choice`・`word`・`close_word`・`wording` と言語ごとの 6 ファイルを足し、`SplitKind::ALL` を足した。`no_std` のまま・依存の追加なし。**画面の文言は移していない**（どの画面も今までどおり）。
- 試験 7 件：設定の語が往復する・OS のロケール 9 つ（`ja_JP.UTF-8`・`zh-Hant-TW`・`zh_HK.UTF-8`・`es_MX@euro`・`C`・空 など）の解決／希望の語が往復し、`system` は観測できなければ English／**6 言語 × 10 語がどれも空でなく、前後に空白が無い**／日本語の語が今の画面の文言と同じ／ボタンの押すキー（`(S)`・`(D)`・`(Esc)`）がどの言語でも同じ／閉じるときの確認の文が、日本語のまま別の言語に写されていない。
- 語か言語を足して表に抜けがあると、`match` の網羅性でコンパイルが落ちる（表は `_` の腕を持たない・RS-002）。試験の「全部の語」は、まとまりごとの `ALL` をつないで作る。
- `cargo test --locked -p nene-ledger-core` は 323 件成功（316 → 323）。`make test-windows` で Windows のターゲットの core も 323 件成功。`make lint`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。抑制・ゲートの緩和は無い。
- 確かめていないこと：画面に出したときの見え（まだ出していない）・訳の質（中国語・韓国語・スペイン語は母語の人の目を通していない）・字形（LANG-04）。機能の状態は変えていない。

## 197. 表示言語の希望を設定に残し、OS の言語を観測する（2026-12-07・GitHub Issue #778）

- LANG-02・LANG-03・FR-023/034・ARC-006/007/009・RS-010・CNF-012・QLT-012/013・ADR0011（決定 3・4 と実装補足）。application の設定の型と設定のファイル（版 4）に表示言語の希望を足し、adapters-x11 と adapters-windows に `display_language`（OS の表示言語の観測）を足した。依存の追加なし（`Win32_Globalization` は既に有効）。**画面にはつないでいない。**
- 試験：設定のファイルは、7 つの希望（`system` と 6 言語）が往復する・韓国語を選んだときの全文（`version = 4` … `language = ko`）・既定の希望は版 1 のまま（今までのファイルと同じバイト列）・版 4 で鍵が無ければ `system`・版 3 以下の `language`・知らない言語・鍵の重なりは読まない。X11 は最初の空でない変数で決まり、優先の高い値が `C` や知らない言語なら後ろの値で補わない。Windows は地域名 4 つ・知らない言語・空・終わりの 0 の後ろを読まない・対にならない代用符号、に加えて**実機の観測が名前を返し、落ちない**こと。
- 初回の実行で既存の試験が 1 件落ちた。「知らない版」の例に `version = 4` を使っていたためで、版 4 を足したので例を版 5 に替えた（試験の意図は同じ）。
- `cargo test --locked -p nene-ledger-application` は 643 件成功（642 → 643）。adapters-x11 は 7 件（6 → 7）。`make test-windows` で Windows のターゲットの application 643 件・adapters-windows 11 件（9 → 11）成功。`make lint`・`make lint-windows`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。抑制は Win32 を呼ぶ関数 1 つの `#[expect(unsafe_code, reason = "RS-010: …")]`（下の PR に書く）。ゲートの緩和は無い。
- 確かめていないこと：施主の実機が返す地域名そのもの（試験は「名前が返る」ことだけを見る）・画面での切り替え（まだ無い）・版 4 のファイルを古い exe に読ませたときの実際の見え。機能の状態は変えていない。

## 198. CP932 の拡張を見分ける規則（2026-12-07・GitHub Issue #780）

- JP-01・OPEN-09・FR-002・ARC-003/007・RS-002/007・QLT-008/012・ADR0015（決定 5 と実装補足）。core に `shift_jis_extension`（`ShiftJisExtension::first_in`・`of_pair`）を足した。`no_std` のまま・依存の追加なし。**画面にはつないでいない。**
- core の試験 4 件：JIS だけの列（16 区の最初・84 区の最後・`0x8160`・半角カナ・ASCII）に拡張が無い／5 種類の拡張が位置つきで見つかる（`①`・`㈱`・`髙` の 2 つの符号・外字・`0x80`）／字の 2 バイト目を先頭として読まない・2 バイト目になれないバイトが続く先頭を 1 バイトとして飛ばす・先頭で終わる列／拡張の隣の区（14・85〜88・93〜94 区）は拡張でない。
- store の試験 2 件（`encoding_rs` と突き合わせ）：1 字に復号できる 2 バイトの組 9,604 のうち、拡張でない組が **6,879（JIS X 0208 の文字の数と同じ）**、拡張が 83・374・388・1,880／揉める 7 つの位置がどの字に復号されるか（ADR 0015 の実装補足に書いた）。
- 変異確認：13 区の終わりを `0x9F` から `0xA0` にすると core の試験が 1 件落ち、`0xEE` を拡張から外すと store の数の試験が落ちた。戻して成功を確かめた。
- `cargo test --locked -p nene-ledger-core` 327 件（323 → 327）・store 23 件（21 → 23）成功。`make test-windows` で Windows のターゲットは core 327 件・store 22 件成功（store は OS で試験の数が違う）。`make lint`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。抑制・ゲートの緩和は無い。
- 確かめていないこと：JIS X 0208 の版の違い（1978・1983・1990）・JIS X 0213。機能の状態は変えていない（JP-01 は選ぶ手段が無いので `未着手` のまま）。

## 199. 表示言語を画面の状態に通し、閉じるときの確認を 6 言語にする（2026-12-07・GitHub Issue #782）

- LANG-01・LANG-02・FR-034・ARC-001/006/011・RS-002・CNF-012・QLT-012/013・ADR0011（決定 2・4 と実装補足）。core の閉じるときの確認の語に 2 つ足し（8 語）、application の `ClosePrompt` が言語を持ち、`Document` に `language`・`set_language` を足し、app の `Preferences` が表示言語を決める。`CloseChoice::label` と `ClosePrompt` の文言の定数は消した（文言は core の表だけ）。
- 試験：既存の確認の段の試験（日本語の文言・配置・当たり判定）はそのまま通る／言語を英語にすると問いとボタン 3 つが英語になる／**6 言語のどれでも、ボタンの幅がその文言の幅で、ボタンの中を押すとそのボタンが返る**／外から変わったときのボタンは別の語（スペイン語で確かめた）。core の「ボタンの押すキーはどの言語でも同じ」に 2 語を足した。
- 画面：Xvfb（1024×640）で、ロケールを `en_US.UTF-8`・`ko_KR.UTF-8`・`ja_JP.UTF-8` にして起動し、セルを 1 つ変えて閉じるボタンを押した。確認の段が英語・韓国語・日本語で出て、ボタンは文言に合う幅で並んだ（韓国語の字も `Noto Sans CJK JP` の代わりの字形で出た）。ほかの文言（状態の行・詳細ペイン・操作の入口）は日本語のまま。
- clippy の行数の上限（`Document::open` が 61 行）に当たったので、変数を 1 つ畳んだ（振る舞いは同じ）。
- `cargo test --locked` は core 327・application 644（643 → 644）・app 132 件成功。`make test-windows` で Windows のターゲットも成功（下の PR に数）。`make lint`・`make lint-windows`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。抑制・ゲートの緩和は無い。
- 確かめていないこと：Windows の実機の画面での見え（試験と組み立てだけ）・訳の質・中国語とスペイン語の画面。機能の状態は変えていない。

## 200. パレットから表示言語を選ぶ（2026-12-07・GitHub Issue #784）

- LANG-03・LANG-01・FR-023/034・ARC-001/006/011・RS-002・CNF-012・QLT-012/013・ADR0011（決定 3・5 と実装補足）。application に `CommandId::ChooseLanguage`・`PaletteMode::Languages`・`PaletteItem::Language`・`PaletteOutcome` の 4 つ（開く・試す・決める・戻す）・`Notice::Language` と描画を足し、app の `Preferences`（試す・決める）と `Viewer` をつないだ。core の語は 14 個。
- 試験（application 644 → 648）：「language」と打って決めると段を開く合図が返る／段では 7 行が並び、↓ で試す合図・Enter で決める合図・Esc で開いたときの希望へ戻す合図が返る／`zh` で 2 行・`한국` で 1 行・`system` で 1 行に絞れ、行のクリックで決まる／知らせが替えた後の言語で出る（英語・日本語・韓国語）。操作の数を 59 から 60 にした既存の試験 2 件と、別名が名前と重ならない試験に合わせて直した（別名から「言語」を外した）。
- 画面：Xvfb（1024×640・`ja_JP.UTF-8`・空の設定）で、Ctrl+Shift+P →「language」→ Enter → ↓ 5 回 → Enter。段に 7 行（1 行は送りの先）が自分の名前で並び、韓国語を選んでいる間は案内と「OS に従う」が韓国語になり、決めると状態の行に「표시 언어: 한국어」が出て、設定のファイルは `version = 4` … `language = ko` になった。続けてセルを変えて閉じるボタンを押すと、確認の段が韓国語で出た。
- clippy の行数の上限（操作の表の 5 つの関数が 61 行）に当たったので、既存の流儀（`problem_name` と同じ小分けの関数）で配色と表示言語の名前・読み・検索語・別名と、文字の大きさの向きを分けた。試験の複雑さの上限には、試験を 3 つに分けて合わせた。
- `cargo test --locked` は core 327・application 648・app 132 件成功。`make test-windows` の結果は下の PR。`make lint`・`make lint-windows`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。抑制・ゲートの緩和は無い。
- 確かめていないこと：Windows の実機の画面での操作・訳の質。機能の状態は変えていない（LANG-03 は「全部の語に効く」まで `未着手` のまま）。

## 201. 操作の名前を文言の表へ移す（2026-12-07・GitHub Issue #786）

- LANG-01・FR-034・ARC-001/011・RS-002・CNF-012・QLT-012/013・ADR0011（決定 2 と実装補足）。core に `command_word` と区分ごとの 8 つの `enum`・言語ごとの `wording_<言語>_commands` を足し、application の `CommandId` に `word`・`name_in` と対応の表を足して、名前のリテラル（`name` の 60 行・`detail_toggle_name`・`problem_name`・`look_name`）を消した。app はパレットを開く 9 か所で表示言語を渡す。
- 試験：core は「6 言語 × 75 語が空でない」に操作の語が入り、「次に選ぶものがある操作は、どの言語でも『…』で終わる」を足した（327 → 328）。application は「どの操作も語の表に 1 度だけ・同じ語を 2 度使わない」「日本語の名前が移す前の 59 個と同じ」「言語で名前が替わる（英語・繁体字・簡体字・韓国語・スペイン語）」を足した（648 → 651）。
- 画面：Xvfb で `en_US.UTF-8`・`es_ES.UTF-8`・`zh_TW.UTF-8` で起動してパレットを開いた。**1 回目は、英語で開いた直後の一覧が日本語のままだった**（字を打ったスペイン語は正しく出た）。開くときに言語を渡すよう直して撮り直し、英語と繁体字で名前が出るのを見た。見出し（「よく使う」「ファイル」）・欄の案内・状態の行はまだ日本語。スペイン語の長い名前 2 つがキーの表示に触れたので、短く言い直した。
- 作業中の誤り 2 つ：古い関数を消すスクリプトが隣の関数（`moving`）を巻き込んだ（コンパイルで気づき、差分を見て戻した）。この節を書くシェルの書き方を誤り、文中のコマンドの名前が実行された（走ったのは試験・lint・規約検査・rustdoc だけ。文書が壊れたので 2 つの文書を戻して書き直した）。
- `cargo test --locked` は core 328・application 651・app 132 件成功。`make test-windows` の結果は下の PR。`make lint`・`make lint-windows`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。抑制・ゲートの緩和は無い。
- 確かめていないこと：Windows の実機の画面・訳の質・表示言語の名前での検索（GitHub Issue #787）。機能の状態は変えていない。

## 202. 数を含む文の型紙と、状態の行の基本の文（2026-12-07・GitHub Issue #789）

- LANG-01・FR-034・ARC-001/003/011・RS-002・CNF-012・QLT-012/013・ADR0011（決定 2 と実装補足）。core に `wording::fill`（型紙の穴を引数で埋める）と `status_word`（30 語）・言語ごとの `wording_<言語>_status` を足した。application の `index_status`・`reading_index_status`・`width_status`・`format_status`・`cursor_status`・`quoting_short_name`・`delimiter_name` が表示言語を受け、文言のリテラルを消した。
- 試験：core は「どの言語の型紙も日本語と同じ番号の穴を持ち、穴は 0 から詰まっている」（105 語 × 6 言語）と、`fill` が言語ごとの位置に引数を入れる・足りない引数の穴は空・引数の中の `{0}` をもう 1 度は埋めない、を足した（328 → 330）。application は、**既存の 651 件が日本語を渡すだけでそのまま通った**（日本語の文は 1 字も変わっていない）うえに、言語で文が替わる 1 件を足した（652）。
- 画面：Xvfb（`en_US.UTF-8`）で、状態の行が「Data rows: 2 (header rows: 1) · UTF-8 · Comma-separated · LF · Columns: 2 · Row 2 · Column 1」と出た。韓国語でも撮った。詳細ペインの帯と右の案内はまだ日本語。
- clippy の `disallowed_names`（`data`）に当たり、変数の名前を替えた。
- `cargo test --locked` は core 330・application 652・app 132 件成功。`make test-windows` の結果は下の PR。`make lint`・`make lint-windows`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。抑制・ゲートの緩和は無い。
- 確かめていないこと：Windows の実機の画面・訳の質・狭い窓で英語の文が収まるか（日本語より長い）。機能の状態は変えていない。

## 203. 知らせの文を文言の表へ移す（2026-12-07・GitHub Issue #793）

- LANG-01・FR-034・ARC-001/003/011・RS-002・CNF-012・QLT-012/013・ADR0011（実装補足）。core に `notice_<まとまり>_word`（14 個・145 語）と言語ごとの表を足し、application の `notice_status`・`outside_status`・`totals_status`・`skipped_note` が表示言語を受ける。`RAGGED_TOTALS`（定数）は `ragged_totals(language)` に替えた。
- この変更は、別の作業木で走らせたサブエージェント 1 席が作り、統合する側が枝を受け取って全部の検証を走らせ直した（席の報告の数字は使っていない）。本番の側に残る日本語の文字列は、別の数え方（正規表現でリテラルを数えるスクリプト）で `status_line.rs` が 0 であることを確かめた。
- 試験：application に、言語で文が替わる試験を 4 つ足した（652 → 656）。既存の試験は日本語を渡すだけでそのまま通った。app の試験 1 つは、試験の窓が英語で立つために日本語の知らせを期待して落ちたので、試験の中で表示言語を日本語にした。
- `cargo test --locked` は core 330・application 656・app 132 件成功。`make test-windows` は core 330・application 656・app 133 件ほか、失敗 0。`make lint`・`make lint-windows`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。抑制・ゲートの緩和は無い。
- 確かめていないこと：画面（長い英語やスペイン語の知らせが状態の行の幅に収まるか）・Windows の実機・訳の質（母語の人の目を通していない）。行の知らせと書き出しの知らせに埋める文（`record_text`・`ExportFormat::describe`）は別の Issue（#794・#795）で移すので、この時点では日本語が混ざる。機能の状態は変えていない。

## 204. 表・詳細ペイン・セルの表示の文を文言の表へ移す（2026-12-07・GitHub Issue #794）

- LANG-01・FR-034・ARC-001/003/011・RS-002・CNF-012・QLT-012/013・ADR0011（実装補足）。core に `table_<まとまり>_word`（7 個）と根の 3 語（合わせて 99 語）を足し、application の `document`・`detail_painter`・`cell_display`・`record_text`・`record_preview`・`startup_prompt`・`chrome_painter`・`go_to_target`・`cut_record`・`replace_breakdown` から本番の側の日本語の文字列を消した。
- サブエージェント 1 席が別の作業木で作り、統合する側が main（第 203 節の後）へ載せ直した。衝突は `document.rs` の 2 か所（集計の文の言語・置換の件数の文）で、両方の変更を生かして解いた。席が担当の外で直せなかった行の知らせ（`status_line` から `record_text` を呼ぶ 1 行）は、統合のときに表示言語を通し、日本語の包みの関数を消した。検証は載せ直した後に全部走らせ直した。
- 試験：application は 656 → 662。状態の行の右の案内の当たり判定（英語）・「≡ 操作」の文言が全言語で幅に収まること・言語で文が替わること、を足した。既存の試験の日本語の期待値は変えていない。
- `cargo test --locked` は core 330・application 662・app 132 件成功。`make test-windows` は core 330・application 662・app 133 件ほか、失敗 0。`make lint`・`make lint-windows`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。抑制・ゲートの緩和は無い。
- 確かめていないこと：画面（起動の入口の箱・詳細ペインの見出しの行・置換の欄の案内で、長い訳がはみ出すか）・Windows の実機・訳の質。内訳の行が 64 桁に収まることの試験は日本語だけを見ている。機能の状態は変えていない。

## 205. パレットの文を文言の表へ移す（2026-12-07・GitHub Issue #795）

- LANG-01・FR-034・ARC-001/003/011・RS-002・CNF-012・QLT-012/013・ADR0011（実装補足）。core に `palette_<まとまり>_word`（14 個・176 語）を足し、application の `palette_painter`・`palette_heading`・`palette_layout`・`command_palette`・`column_task`・`reading_choice`・`reading_aspect`・`export_format`・`export_aspect`・`export_line`・`key_guide`（表示する名前）・`about_line`・`encoding_wording`・`structure_wording` から本番の側の日本語の文字列を消した。
- サブエージェント 1 席が別の作業木で作り、統合する側が main（第 204 節の後）へ載せ直した（衝突なし）。席どうしの担当の境目に残っていた日本語の口 2 つ（書き出しの知らせに埋める形式の文・行へ飛ぶ先の文）は、統合のときに表示言語を通して消した。検証は載せ直した後に全部走らせ直した。残りの文字列は別のスクリプトで数え、application は検索の手がかりだけであることを確かめた。
- 試験：application は 662 → 668。条件の札が 6 言語で欄に収まり当たり判定が合うこと・探す段と置換の段の案内が 6 言語で 64 桁以内・言語で文が替わること、を足した。
- 画面：Xvfb（1024×640）で、英語（開いた直後）・スペイン語（「repl」）・韓国語（「export」）・繁体字（当たらない語）のパレットを見た。パレット・詳細ペインの帯・状態の行・「≡ 操作」が表示言語で出た。**英語とスペイン語は、この幅で状態の行の末尾（カーソルの位置）が「…」に畳まれる**（日本語・韓国語・繁体字は全部入る）。畳む仕組みが働いた結果で、重なりや切れは無い。
- `cargo test --locked` は core 330・application 668・app 132 件成功。`make test-windows` は core 330・application 668・app 133 件ほか、失敗 0。`make lint`・`make lint-windows`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。抑制・ゲートの緩和は無い。
- 確かめていないこと：パレットの各段（書き出し・読み方・列の操作・問題の一覧）の画面での幅・Windows の実機・訳の質。app の失敗の文と Windows のファイルを選ぶ画面はまだ日本語。機能の状態は変えていない。

## 206. 検索を表示言語の名前で当てる（2026-12-07・GitHub Issue #787）

- LANG-01・FR-034・ARC-001/011・RS-002・QLT-012/013・ADR0011（実装補足）。application の `palette_search` の `commands`・`commands_with_recent`・`key_list`・`readings`・`candidates` が表示言語を受ける。日本語でない画面は、出ている名前と英語の検索語で当てる（`shown_rank`）。
- 試験：5 言語 × 60 操作で、**出ている名前（詳細ペインを開いたときと閉じたときの両方）をそのまま打てば、その操作が必ず候補に入る**。英語の「sa」の 1 番目が「Save changes」・英語の画面で「sagasu」は当たらない・日本語の画面では今までどおり当たる。スペイン語は大文字でも、名前の途中の語でも当たる。キーの一覧は英語の名前の一部で当たる。application は 668 → 672。既存の試験は日本語を渡すだけでそのまま通った。
- 途中の失敗：「英語の sa で『探す』が出ない」と書いた試験が落ちた。探すの英語の検索語に `kensaku` があり「sa」を含むため（検索語は言語に依らず当てる決まり）。試験を「sagasu では当たらない」に直した。
- 画面：Xvfb でスペイン語の画面に「guardar」と打ち、「Guardar cambios」「Guardar como」の 2 件が出た。
- `cargo test --locked` は core 330・application 672・app 132 件成功。`make test-windows` は core 330・application 672・app 133 件ほか、失敗 0。`make lint`・`make lint-windows`・`make conformance`・`make doc-check`・`cargo fmt --check` 成功。抑制・ゲートの緩和は無い。
- 確かめていないこと：中国語・韓国語の IME で打った字での当たり（試験は名前の文字列を直に渡している）・Windows の実機。機能の状態は変えていない。

## 207. 5 言語の文言を専門家の人物設定で見直す（2026-12-07・GitHub Issue #804）

- LANG-01・FR-034・ARC-001・RS-002・QLT-012/013・ADR0011（実装補足）。英語 128・簡体字 約 140・繁体字 114・韓国語 約 280（うち約 100 は括弧の前の空白）・スペイン語 約 175 個を直した（数は各席の報告による。差分は 5 言語で 約 890 行）。core に `PaletteAboutWord::Distribution`、application に `AboutLine::Distribution` を足した（語は 528 個）。
- 各席は自分の言語の表だけを触り、試験は触らない決まりにした。**試験が訳の文字列を固定していて席が直せなかった文**（英語 5・繁体字 2・簡体字 2・スペイン語 4・韓国語 2）は、統合のときに表と試験を一緒に直した。韓国語の 1 つは文法の誤りだった（型紙 `{0}로` は `UTF-16` のとき誤り。`{0} 인코딩으로` にした）。
- 画面（Xvfb 1024×640・6 言語）：「このアプリについて」を開くと、直す前から英語とスペイン語と繁体字で行の右が切れていた（無保証の行の末尾・ライセンスの要旨）。要旨を 2 行に分け、3 つの行を短くして、**6 言語とも全部の行が切れずに出る**ことを見た。行の幅を機械で確かめる試験は置いていない（字体で幅が変わるため）。
- `cargo test --locked` は core 330・application 672・app 132 件成功。`make test-windows`・`make lint`・`make lint-windows`・`make conformance`・`make doc-check`・`cargo fmt --check` の結果は下の PR。抑制・ゲートの緩和は無い。
- 確かめていないこと：母語の人による確認・Windows の実機の画面・長くなった文が狭い窓で切れないか（幅の試験が通ることだけ）・パレットで各言語の語を IME で打って当たるか。機能の状態は変えていない。

## 208. 正式の Identity で 1.0.0 の包みを作り、包みの中で起動する（2026-12-08・GitHub Issue #801）

- QLT-001・QLT-013・ADR0035（決定 5）。`packaging/msix/identity.env` を Partner Center の「製品 ID」の値に替えた。production・仕様・依存・機能の状態・ゲートは変えていない。
- `make msix`：`notices-check` と `build-windows` の後、`makepri`／`makeappx` が成功。`NeNeLedger_1.0.99.0_x64.msix`（SHA-256 `1d6fad1db2dbd83fbd7677f2b3104286b38de7090c9a6309ba893a64213ed731`・17 個）。同梱の exe は Cargo の出力と同じ（SHA-256 `c9df92a652196c9c4a5ff5e9b7e8770cfc47654e0aa30fa275883b4bf9c7bf7f`・`--version` は `NeNe Ledger 1.0.0`・main `e3dd4f7` から 2026-12-08 01:08 に構築したもの）。包みから取り出した宣言で `Identity` の `Name`・`Publisher`・`Version="1.0.99.0"` と `PublisherDisplayName`・6 つの `Resource` を見た。
- 開発用の登録（`Add-AppxPackage -Register <layout>/AppxManifest.xml`・事前に同じ名前の登録が無いことを確認）：`PackageFullName` は `HideyukiMori.NeNeLedger_1.0.99.0_x64__3sft4ch5kzywy`。**Package Family Name が Partner Center の表示（`HideyukiMori.NeNeLedger_3sft4ch5kzywy`）と一致**した。
- `Invoke-CommandInDesktopPackage` で専用の CSV（BOM つき UTF-8・CRLF・日本語 2 行・引用された `a,b`・頭が 0 の `001`）を開いた。窓の題は `sample.csv — NeNe Ledger`、実行の場所は layout の exe。1024×640 を PrintWindow で撮り、日本語の 2 行・`a,b`・詳細ペインの `001`・状態の行（UTF-8（BOM）・カンマ区切り・CRLF）を画像で見た。6 秒後も生きており、`CloseMainWindow` で終了、今回の登録だけを `Remove-AppxPackage` で外した。外した後の登録 0・プロセス 0・CSV の SHA-256 は前後で同じ。
- 初回で通った。確かめていないこと：WACK（昇格が要る・施主の手番）、署名された包みの通常のインストールと更新、Partner Center が包みを受け取るか、日本語以外の表示言語での包みの中の画面、編集と保存。これは Store の認定の証拠ではない。

## 209. 掲載の 4 枚を 1.0.0 の画面と画素で照らす（2026-12-08・GitHub Issue #801）

- QLT-001・QLT-013・ADR0035。production・仕様・依存・機能の状態・ゲートは変えていない。変えたのは `docs/store/screenshots/04.png` と記録だけ。
- Windows の一時フォルダに専用の場所を作り、1.0.0 の exe（SHA-256 `c9df92a6…bf7f`・第 208 節と同じ）と見本 `products.csv`（SHA-256 `3b601661…517d`）と専用の設定（`version = 2`・`theme = neutral-light`・`zoom = 100`・`detail = open`）を置き、`APPDATA` をそこへ向けて起動した。施主の設定は読んでいない。操作は `tools/winui.ps1`（1366×768・品番の列の境目を 119 → 164・詳細ペインの境目を 505 → 540・備考を選んで詳細の本文を 2 度押し・Esc・Ctrl+F・「ノート」・Alt+K・Enter・Esc・「≡ 操作」）。
- 撮った 4 枚と掲載の 4 枚の差（Pillow の `ImageChops.difference().getbbox()`）：01・02・03 は差なし。04 は (932,82)〜(1019,161) の範囲だけ（操作の数 `59 / 59` → `60 / 60` と右の帯）。04 を差し替えた（新しい SHA-256 `41c733fceaf32699560106ddc243e0be05f487bf3bb3da7a5873c6d5ca3db634`）。
- 1 回目の試行は、02 で 2 度押しした場所が違い、03 で Alt+K と Enter を打たなかったので、02〜04 が広い範囲で違って見えた。画面の作りの違いではなく操作の違いと目で確かめ、起動し直して同じ操作でやり直した結果が上。
- 終わりに窓を `CloseMainWindow` で閉じ、この場所の exe のプロセスが 0・見本の SHA-256 が同じであることを見た。Ctrl+F と Alt+K は窓を前面にして送った（施主の画面で一瞬前に出る）。
- 確かめていないこと：日本語以外の言語の画面を掲載に使うこと、ほかの倍率と配色、Partner Center が画像を受け取るか。

## 210. 失敗の文と Windows のファイルを選ぶ画面を文言の表へ移す（2026-12-08・GitHub Issue #810）

- LANG-01・FR-034・ARC-001・RS-002・QLT-012/013・ADR0011（実装補足）。core に 46 語（語は 574 個）。app の `saving.rs`・`main.rs`・`viewer.rs`・`encoding_inspection.rs`・`encoding_snapshot.rs`・`preferences.rs`・`opening.rs` と ui-win32 の `desktop.rs` から、利用者に出る日本語の文字列が無くなった（残るのは測定用の `--dump` の注意と `--find` の出力）。
- 試験：core 331（全部の語が 6 言語にあり・穴の番号が日本語と同じ・失敗の文に日本語をそのまま写した行が無い）、app 134（保存の失敗の文が言語で替わり数が穴に入る・無題の題・書き出しの名前）、application 672。`make test-windows` は core 331・application 672・ui-win32 25・app 135 ほか全部成功。`make lint`・`make lint-windows`・`make conformance`（694 ファイル）・`make doc-check` 成功。抑制・ゲートの緩和は無い。
- 端末（Linux・設定の `language` を 6 通り）：無いファイルを開くと 6 言語の文が出て、末尾に `Open(NotFound)` が括弧で付く。無い配色の名前でも 6 言語の文が出る。
- Windows の実機（release の exe・専用の設定）：`language = en` で Ctrl+O の画面の題が `Open — NeNe Ledger`、Ctrl+Shift+S が `Save As — NeNe Ledger`。`language = ko` でも題が替わることを字数で見た（WSL の端末が韓国語を `?` に化かすので、字そのものは読めていない）。画面はやめて閉じ、窓は通常の終了。
- 日本語の文は 3 つの人物設定の監修（読み取りだけの 3 席）の指摘を入れた。ほかの 5 言語の新しい 46 語は、母語の人物設定の目も通していない（このセッションが書いた）。
- 確かめていないこと：Windows のメッセージの窓に出た文を目で読むこと（文を作る経路は端末と同じ）、ファイルの種類の名前を画面で読むこと、簡体字・繁体字・スペイン語の Windows の画面、包み（MSIX）の中での表示。機能の状態は変えていない。

## 211. 日本語の文言を 3 つの人物設定の監修で直す（2026-12-08・GitHub Issue #812）

- LANG-01・FR-034・ARC-001・QLT-012/013・ADR0011（実装補足）。core の日本語の表 6 ファイルで 115 文を直し、語の注釈の写し 25 ファイルを合わせた。application・app の試験が固定している日本語の文を、同じ直しに合わせた（17 ファイル）。語の数（574）・穴の番号・ほかの 5 言語の表は変えていない。
- 試験：Linux は全クレートで 1,465 件成功・失敗 0（core 331・application 672・app 134 ほか）。`make test-windows` は core 331・application 672・ui-win32 25・app 135 ほか全部成功。`make lint`・`make lint-windows`・`make conformance`（694 ファイル）・`make doc-check` 成功。抑制・ゲートの緩和は無い。
- 途中で落ちた試験が示したこと：条件の札を「大文字小文字を区別」にすると `the_condition_chips_fit_in_every_language` が落ちる（札が欄に収まらない）ので、その語は戻した。操作の名前に「閉じていない」が入ると `aliases_are_not_already_in_the_name` が落ちるので、別名の表から外した。
- 掲載の文（`docs/store/listing-ja.md`）は、誤った助詞・画面と違う呼び名（壊れた行）・意味の取りにくい語（流派・同一性・読み戻す・往復）を直し、検索の語を 2 つ替えた（表・大きなファイル → CSV 編集・文字化け）。
- 確かめていないこと：直した日本語の文を画面で目で読むこと（長くした文が状態の行や案内の欄で切れないか）、掲載の画像 01〜04 に写る文が変わったか。母語の専門家の確認ではない。機能の状態は変えていない。

## 212. 文言の直しの後の 1.0.0 の包みと掲載画像（2026-12-08・GitHub Issue #814）

- STORE-01・QLT-012/013・ADR0035。main `1466937` で `make msix` 成功。包みの SHA-256 `2c673b14f9d640b139e5b87c464d5b05d54f84fca035ae54bd00252ec02cc8be`、exe `c88a8ce8784917a66f42580bc413b73f2a94d4a2080d9d03aaf4b8324e041f89`。
- 包みの中での起動（`Add-AppxPackage -Register` → `Invoke-CommandInDesktopPackage`）：事前の登録 0、版 `1.0.99.0`、発行者 `CN=C37230AA-B52D-403B-9BFD-E7980F088422`、窓の題あり、6 秒後に生存、通常の終了、登録の解除後の登録 0・残ったプロセス 0、見本の SHA-256 が前後で同じ。
- 掲載の 4 枚を同じ操作で撮り直して画素で比べた：01・04 は差なし、02 は (869,550)–(1261,566) の案内の文だけ、03 は (591,687)–(600,696) の 7 画素（最大 16/255）。02 だけを差し替えた（`d6927c512d0fc105bcfa67f949eeadf36bd2dee4cd0546e9d59e720d351cd94a`）。撮影用のプロセスは通常の終了。
- 確かめていないこと：WACK、署名された包みからの導入、ストアの認定。機能の状態は変えていない。

## 213. 1.0.0 の包みの WACK の結果と、補助スクリプトの一覧の修正（2026-12-08・GitHub Issue #816）

- STORE-01・QLT-012/013・ADR0035。施主が管理者の PowerShell で `tools/wack.ps1` を、包み SHA-256 `2c673b14f9d640b139e5b87c464d5b05d54f84fca035ae54bd00252ec02cc8be` に走らせた（2026-12-08 22:05・appcert 10.0.26100.7705・`APP_TYPE` Centennial・x64）。**総合 `WARNING`。** 検査 24 のうち PASS 22・FAIL 1・WARNING 1。
- FAIL（任意の検査）「ブロック済みの実行可能ファイル」：`kernel32.dll!CreateProcessW` への参照と、`cmd.exe` への参照。`cmd.exe` の文字列は exe の中に 2 つあり（`strings` で確認）、このリポジトリのソースには無い（`grep`）。Rust の標準ライブラリ由来。
- WARNING（必須の検査）「DPIAwarenessValidation」：「バイナリ nene-ledger.exe を処理できませんでした」「DPI 対応ではありません」。exe にマニフェストの埋め込みが無い（`build.rs` もリソースの定義も無い）。実行時は `SetProcessDpiAwarenessContext` を呼んでいる（`crates/ui-win32/src/ui.rs`）。
- `tools/wack.ps1`：合格でない検査だけを出すように直した。`tools/wack-test.ps1` に警告のある報告の例（`warning-report`）を足し、Windows で 6 例とも成功（合格した検査と `System.Xml` が出ないこと・合格でない検査と文が出ることを見る）。直した出し方を今回の本物の報告に当てて、上の 2 つだけが出た。appcert そのものは走らせ直していない。
- 確かめていないこと：ストアの認定がこの 2 つをどう扱うか。署名された包みからの導入。ADR 0035 の状態と機能の状態は変えていない。

## 214. 英語の掲載画像（2026-12-08・GitHub Issue #818）

- STORE-01・QLT-013・ADR0035。提出する包みの中と同じ exe（`c88a8ce8…1f89`）を、専用の設定（`language = en`・`neutral-light`・100%・詳細ペインを開く）と英語の架空の見本（`docs/store/screenshots/en/products.csv`）で開き、`tools/winui.ps1` で 1366×768 の 4 枚を撮った。4 枚を目視。見本は前後でバイト列が同じ。撮影用のプロセスは通常の終了。
- 最初は日本語の見本のまま撮り、施主の指摘（データも英語に）で見本を作って撮り直した。1 回目の 03 は、前の撮影のかなの区別が設定に残っていたので、外して撮り直した。
- 撮影で見つけたこと：検索の欄の英字の末尾にカーソルが重なる（GitHub Issue #819。日本語の語では出ない）。直していない。
- 確かめていないこと：ほかの 4 言語の画面の掲載画像（足していない）。機能の状態は変えていない。

## 215. 1.0.0 の Microsoft Store での公開と、文書の更新（2026-12-09・GitHub Issue #801）

- QLT-001・QLT-013・ADR0035。施主から「申請が通った」と報告を受けた。掲載の URL <https://apps.microsoft.com/detail/9NWL80964HVB>（Store ID `9NWL80964HVB`）を `hl=ja-jp&gl=JP` と `hl=en-us&gl=US` で取り、どちらも HTTP 200、題は「NeNe Ledger - Windows に無料でダウンロードしてインストールする | Microsoft Store」と「NeNe Ledger - Free download and install on Windows | Microsoft Store」。
- 文書だけを変えた：README（配り方をストアに・できることを 1.0.0 に）・`docs/store/README.md`・ADR 0035 の末尾・ROADMAP・DEVELOPMENT_WORKFLOW 第 10 節・掲載の文の見出し・`docs/release/1.0.0.md`・CLAUDE.md 第 6 節。production・依存・機能の状態・ゲートは変えていない。README の「できること」は `docs/release/1.0.0.md` と `docs/store/listing-en.md` から写した。
- 確かめていないこと：掲載のページの本文（版・区分・年齢区分・言語）、ストアからのインストールと起動、ストアが署名した包みの exe が提出した包み（第 212 節）と同じであること、更新の経路。ADR 0035 の planned（WACK の合格）は active にしていない（第 213 節の総合は `WARNING`）。

## 216. 操作パレットの並べ替えと絞り込み（2026-12-12・GitHub Issue #824）

FR-009・FR-010・SORT-01〜03・FILT-02・RS-004・ADR 0040。Linux と Windows で app の `row_query_palette_uses_edits_and_returns_to_original_line` が成功。編集した値を含む一覧、同値の元順、移動、中止、原本バイト不変を確認。application の `row_query`・`export_planning::tests`・`planned_features_are_named` も両 OS 各 18 件成功。欠損と空欄、末尾空白、複数キー、数値と自然順、入力拒否、予算とページ境界を含む。Linux の store の `encoding_check_job::tests` は 3 件成功。

Linux は `cargo test -p nene-ledger -p nene-ledger-application -- row_query export_planning::tests planned_features_are_named` と `cargo test -p nene-ledger-store -- encoding_check_job::tests` の対象。Windows は x86_64-pc-windows-gnu のテスト実行ファイルで同じ app・application の対象を実行。結果一覧の保持量は見積もりで制限し、一時ファイルへの退避と表本体の表示順への適用は今後の対象。

X11 の実ウィンドウでも Xvfb 上で F1 から `:sort 2 num desc; filter 1 text = Tokyo` を実行。Tokyo 2、Kyoto 50、Tokyo 10 の入力で、撮影した画面の一覧は 4 行目の Tokyo 10、2 行目の Tokyo 2 の順だった。

## 217. 表本体の並べ替えと絞り込み（2026-12-12・GitHub Issue #826）

FR-009・FR-010・SORT-01〜04・FILT-01〜02・UNDO-01・CLIP-01・ADR 0040。第 216 節の一覧を、表で参照する行位置の列に変更。通常保存では保存順の全行を使う。構造を変える操作は解除後に行う。

- Linux で `cargo test -p nene-ledger -p nene-ledger-application -- row_query frame_painter::tests command_palette::tests find_fold::tests find_scope::tests added_search_and_replace find_and_replace_are_scoped` が app 11 件・application 78 件成功。Windows で同じ application の対象 78 件と app の row_query 4 件が成功。
- `row_query_edits_undo_and_save_keep_file_order` で編集・Undo・Redo・保存後の全バイトと表示行数、`row_query_table_uses_edits_and_returns_to_original_order` でコピーと解除、`row_query_search_follows_visible_order` で検索の順と折り返し・該当なしを確認。
- Windows の実窓で winui.ps1 を使い、amount の見出しの矢印から数値の降順を選び、name の見出しで Tokyo と入力し一致を選んだ。表は 4 行目の 10、2 行目の 2。Esc で 2・3・4 行目の 2・50・10 に復帰。原本バイト一致。X11 でも Xvfb で見出しから降順と Tokyo を含む条件を操作。大規模データの退避や速度は未検証。

## 218. 入力幅と狭い列のメニュー（2026-12-12・GitHub Issue #819・#828）

ARC-011・ADR 0020・FIND-01・SORT-01・FILT-01・QLT-013。UI で測った文字列の幅を使い、application が末尾の省略・選択範囲・キャレットを決める。

- `cargo test -p nene-ledger-application -p nene-ledger-ui-x11 -- palette_painter::tests column_menu::tests frame_painter::tests frame_surface::tests` で 54 件と 8 件成功。末尾空白を含む幅・省略時の末尾・125% の狭い列を含む。
- `make build-windows` 後に Windows の実窓で、幅 46px の id 列に矢印が出てクリックで列メニューが開いた。F1 の入力欄で `:filter 1 text = iiiiiiiiii` のキャレットが左端から約 485px の位置から約 393px の文字末尾に移り、`Notebook東京12` でも末尾に揃った。
- Linux と Windows ターゲットの対象クレートの `cargo clippy --all-targets`、`make conformance`、`make doc-check` 成功。X11 の実窓での位置は未確認。

## 219. 列メニューの値選択と状態表示（2026-12-12・GitHub Issue #830）

ARC-001・ARC-011・ADR 0020・ADR 0040・SORT-01・FILT-01・FILT-02・QLT-013。列見出し直下の「値を選択」で全データ行を非同期照合し、選択を同一列内の OR として既存の Filter と RowQuery に渡す。256 種類または 1 値 4096 バイトを超えた場合は不完全な候補を使わず、条件入力へ案内する。

- `cargo test -p nene-ledger -p nene-ledger-application -- row_query column_menu palette_layout::tests frame_painter::tests measured_advances column_values palette_painter::tests` で app 4 件と application 72 件。型注記後の column_values 3 件も成功。追加後の `cargo test -p nene-ledger-application -- column_menu` でホバー領域とスクロール後の操作位置を含む 4 件成功（重複を除き計 78 件）。
- `cargo clippy -p nene-ledger -p nene-ledger-application --all-targets`、`make conformance`、`make doc-check`、`make build-windows` 成功。
- Windows 実窓で amount の数値降順と city の Osaka・Tokyo を併用し、24・10・2 の 3 / 5 行を確認。再度開いて 2 値が復元され、キャンセル後に city の絞り込みだけ解除し 50・35・24・10・2 に復帰。列幅変更も確認。ホバー背景は描画命令で確認。X11 実窓・大規模ファイルでの速度は未検証。

## 220. 列メニューで文字列条件を先に選択（2026-12-12・GitHub Issue #832）

ARC-001・ADR 0040・FILT-01・FILT-02・QLT-013。列を開いた段階で「含む」「完全一致」を提示。先に文字を入力した場合と同じ RowQuery を作る。

- `cargo test -p nene-ledger-application -- column_menu column_values row_query palette_layout::tests` で 21 件成功。`column_menu_condition_first_keeps_choice_through_typing_and_erasing` で空のまま確定しても適用しないこと、消して再入力したときの条件保持、部分一致と完全一致の差を確認。
- `cargo clippy -p nene-ledger-application --all-targets`、`make conformance`、`make build-windows` 成功。Windows 実窓で city の「含む」を選んで Tokyo を入力し、Enter で Tokyo と Tokyo Bay の 2 / 5 行。同列の「完全一致」を選んで Tokyo を入力し、「適用」をクリックして Tokyo の 1 / 5 行を確認。X11 の実窓は未確認。

## 221. 操作欄と絞り込みの IME 入力位置（2026-12-12・GitHub Issue #834）

FR-020・ARC-011・ADR 0020・ADR 0026・QLT-013。PalettePainter がアクティブな欄のキャレットと同じ実測幅で候補の基準位置を作り、Windows の IMM32 と X11 の XIM に渡す。確定前の文字列は TextEdit で表示し、確定した文字列だけを検索・絞り込みに使う。

- `cargo test -p nene-ledger -p nene-ledger-application -p nene-ledger-ui-x11 -- ime_palette ime_column ime_replace palette_painter::tests spot_below composition_area` で 32 件、`cargo test -p nene-ledger-ui-x11 -p nene-ledger-ui-win32 -p nene-ledger-application -- preedit the_composition_area composing_is_ignored composition::tests xim_client::tests::a_composition focus_and_spot` で 13 件成功（重複あり）。変換中のカーソル、消去・確定、置換の下段、長文省略を含む。
- 対象クレートの Linux・Windows 向け `cargo clippy --all-targets`、`make conformance`、`make doc-check`、`make build-windows` 成功。
- Windows の検証専用ビルドで WM_IME_STARTCOMPOSITION を送り、ImmGetCompositionWindow・ImmGetCandidateWindow で設定を読み戻した。候補位置はパレットで空欄 (180,109) → iii東京 (228,109)、列の「含む」で空欄 (141,134) → 東京 (176,134)。撮影したキャレットの x と欄の下端に一致。実際の変換候補のポップアップと X11 実窓は目視未確認。

## 222. 通常操作と Vim 操作の切り替え（2026-12-12・GitHub Issue #800）

NAV-07 / ARC-001 / ARC-011 / RS-010 / QLT-013。起動時は通常。Vim のキー解釈は application に置き、移動・検索・置換・履歴は従来の経路を使う。設定形式と依存の変更なし。Windows の入力文脈の切り替えに限り、理由を付けて unsafe_code の expect を 1 件追加した。

- cargo test の対象は app・application・core・両 UI の vim_、key_intent::tests、find_query::tests、row_query、command_palette::tests、added_search_and_replace。vim_navigation_and_search、vim_insert_and_toggle、vim_control_u_only_moves_in_normal、vim_substitution_needs_confirmation_and_undo_restores_all、vim_flags_and_escaped_delimiter、vim_regex_and_invalid_commands、両 UI の vim_toggle_and_page_keys が通った。X11 の Ctrl+U は入力で意図に変換し、通常モードでは動かないことを表で確認。
- make build-windows の成果物を Windows で起動。5 行の CSV で F1 → :vim → 2jl、/Osaka、:s/Osaka/Nara/、u、:%s/Tokyo/Edo/g を操作。状態表示・セルの位置・1 セルの変更・2 セルの確認表示・確定後の 2 セルの変更を画面で確認。実 IME の切り替えと X11 の実画面は未確認。

## 223. 状態の行で Basic と Vim を選ぶ（2026-12-12・GitHub Issue #837）

NAV-07 / ARC-011 / QLT-013。ModeSwitch で描画と押下の範囲を共有し、選んだ側を再度押しても反転させない。検索・置換の箱は右寄せにし、暗い配色の一致文字の背景はローズに変更。明るい配色の色は維持。置換の確認を欄に出すときも、読み飛ばしを伴う知らせは状態の行に残す。

- cargo test（app・application・core の search_panels、cover_、replacing_all、palette_painter::tests、nothing_found_is_said、status_line、the_table_wording、replace_guide、palette_layout::tests、theme_derivation::tests、detail_painter::tests、vim_、mode_switch）で 101 件成功。mode_switch_targets_match_the_drawn_labels と search_panels_leave_the_left_columns_visible を追加。cargo clippy、cargo fmt --all -- --check、make conformance、git diff --check が通過。
- make build-windows 後に Windows の 900 × 530 の窓で Vim を押し、2jl、:%s/Tokyo/Edo/g、Esc で中止、i、Esc、Basic を確認。表の一致 2 件・確認欄・詳細の見出しが同時に見え、確認の文は重ならない。ほかの窓寸法で全一致セルが同時に見える保証はない。X11 の実画面は未確認。

## 224. Vim の行・画面・印・検索の移動（2026-12-12・GitHub Issue #839）

NAV-07 / ARC-001 / ARC-011 / QLT-013。Vim 9.1 の既定の行移動をデータ行と列に対応させた。Ex の行範囲は末尾、Ctrl+G は見出しを含む原本の行と列。NORMAL の Enter は次行の最初の非空セル。検索の回数は FindRun に持たせ、同じ一致を一周したら剰余で残りを求める。空行は既存の検索経路で表示値を検査。印は行・列の同一性を記録し、設定ファイルに書かない。

- Windows で Vim 9.1 を設定なしで起動し、先頭 3 文字と末尾 3 文字を空白にした 11 文字 × 10 行に対して位置を採取した。5G5| は (5,5)、:5, 5 は (5,4)、11% は (2,4)、2g_ は (2,8)。make build-windows の実行物で同じ配置の CSV を操作し、見出しを除いた行・列を画面で比較。ma、G、:'a も確認。再試行の一度、最初の撮影時点でセルが編集中だった。検証用の原本に変更なし。別の検証用 CSV で起動直後と切り替え直後から順に撮影し、再現しなかった。原因は未特定。X11 実画面は未確認。
- cargo test（app・application・両 UI の vim_、key_intent::tests、command_palette::tests、find_scope::tests、find_again、going_to_、find_and_replace、row_query::tests）104 件成功。vim_coordinates_and_empty_cells_follow_the_display、vim_marks_and_jump_list_restore_exact_cells、vim_search_count_wraps_without_displaying_intermediate_hits、vim_paragraphs_respect_empty_records_and_keep_search、vim_scan_repeat_and_prefixes_do_not_edit、vim_screen_and_percentage_match_reference、vim_scrolling_changes_origin_and_keeps_cursor_visible、vim_pair_handles_nesting_and_reverse を含む。
- Linux と Windows 対象の cargo clippy --all-targets、cargo fmt --all -- --check、make conformance、git diff --check 成功。保存形式・依存・抑制の変更なし。文字単位の Vim と異なる点は docs/VIM.md に記載。

## 225. オフラインの Vim 操作ガイドと練習（2026-12-12・GitHub Issue #841）

- NAV-07・FR-026。通常モードの F1 と NORMAL の `:help` から同じ操作表を開く。6 言語に対応。練習は 3 行の見本だけを使い、VimGrid・FindQuery・VimSubstitute を再利用する。
- `cargo test -p nene-ledger -p nene-ledger-application -p nene-ledger-core -- vim_help command_id::tests command_palette::tests palette_painter::tests palette_search::tests palette_layout::tests wording::tests` は 114 件成功。ガイドの絞り込み、練習の進行、実際の表の位置・検索・取り消し履歴の保全を確認。
- Linux と Windows GNU 対象の関連クレートで `cargo clippy --all-targets`、`cargo fmt --all -- --check`、`make conformance`、`make build-windows` が成功。抑制追加なし。
- QLT-013。Windows の日本語画面で F1 → vim → Enter → Enter から 2j、gg、/Osaka、:s/Osaka/Nara/、u と入力して各回 Enter。選択行、Nara への置換、Osaka への復帰と完了表示を確認。X11 の実画面は未確認。

## 226. パレットの右寄せ（2026-12-12・GitHub Issue #843）

- NAV-07・QLT-013。PalettePainter が入力欄と同じ TextMeasure でキー表示や件数を測る。右側の描画開始位置から説明の切り抜き位置を決める。測れない場合は従来の表示桁数を使う。
- `cargo test -p nene-ledger-application -p nene-ledger -- vim_help palette_painter::tests palette_layout::tests command_palette::tests composition_area` は 87 件成功。vim_keys_align_by_measured_width_and_leave_space_for_names で長短の異なる 3 例の右端と間隔を検証。
- 関連クレートの Linux・Windows GNU 向け `cargo clippy --all-targets`、`cargo fmt --all -- --check`、`make conformance`、`make build-windows` が成功。抑制追加なし。
- Windows で同じ 900 × 530 の画面を撮影。F1 → vim → Enter で表示した 10 行の右側の文字の右端（横座標 550〜733、各行中心の前後 12 px 以内で緑成分が 100 を超える最右画素）は修正前 680〜721 px、修正後 718〜719 px。X11 の実画面は未確認。

## 227. はじめての Vim（2026-12-12・GitHub Issue #845）

- NAV-07・FR-026・ARC-001。F1 の操作表でモードと入力方法を案内。6 言語の見本で移動・取り消しは即時、検索・置換は Enter で実行。実演と入力は同じ Lesson で処理する。元の表のモード、位置、検索、編集履歴は変更しない。
- `cargo test -p nene-ledger -p nene-ledger-application -p nene-ledger-core -- vim_help command_id::tests command_palette::tests palette_painter::tests palette_search::tests palette_layout::tests wording::tests` は 117 件成功。8 問の移動と更新、誤入力修正、マウス実演、再開、復習のヒント、IME 未確定中の Enter、表に戻った後の状態を確認。
- 関連クレートの Linux・Windows GNU 向け `cargo clippy --all-targets`、`cargo fmt --all -- --check`、`make conformance`、`make build-windows` が成功。抑制追加なし。
- QLT-013。Windows 日本語画面で F1 → vim → Enter → Enter、1 問目をクリックで実演し、k、2j、gg、/Osaka と Enter、:s/Osaka/Nara/ と Enter、u、?、/Kyoto と Enter で完了を確認。X11 の実画面と初心者による利用テストは未実施。

## 228. Microsoft Store 1.1.0 更新候補（2026-12-12・GitHub Issue #847）

- ADR 0035・QLT-013。製品 1.1.0 → MSIX 1.1.99.0。アプリのソースは e701b9e と同じ。`make msix-check`（28 例・引数 2 例・現行版）と `make msix`（notices-check、Windows x64 release、makepri、makeappx）が成功。[提出候補と画像](../store/README.md)を参照。
- MakeAppx unpack と ZIP の CRC 検査が成功。前版と版以外の Identity および収録ファイル名 17 件が一致。展開した exe はビルド出力とバイト単位で一致し、SHA-256 は `790b4ad55bab3cb1338cfbc534c986b26d575c1fc7848c756a68ed99cc3524cb`。
- 展開した exe を Windows で起動し、日英の見本で数量の降順、数値条件、Vim 練習を確認。各終了コード 0、見本 CSV は起動前後で一致。日英各 4 画像の寸法・表示と掲載機能各 18 項目の長さを確認。
- `cargo test -p nene-ledger-core -- number_reading::tests comparison::tests` は 9 件成功。read_number の個別確認で 1e-38 は読め、整数部の 0 と小数部 38 桁では読めないことを再現。#774 の扱いは変更せず明記した。
- パッケージ登録下の実行、WACK、ストアからの更新は未確認。提出・公開なし。抑制追加なし。

## 229. 1.1.0 のパッケージ登録下での起動と WACK（2026-12-12・GitHub Issue #850）

- ADR 0035・QLT-013。第 228 節の MSIX と展開した exe の SHA-256 を再照合。`Add-AppxPackage -Register` と `Invoke-CommandInDesktopPackage` で起動し、`tasklist /apps` で検証窓の PID と `HideyukiMori.NeNeLedger_1.1.99.0_x64__3sft4ch5kzywy` の一致を確認。
- 日本語の見本 CSV で数量 36 から降順、数量 18 以上で 7/12 行、Vim 練習で j を押して Osaka に移ることを実画面で確認。通常終了後の CSV の SHA-256 は第 228 節の見本と同一。検証登録は解除した。
- 同じ MSIX に管理者権限で `tools/wack.ps1` を実行。終了コード 0、報告 XML の SHA-256 は `9b96c26abafd88346bd38be1d8832476cdfdcec15faa577c40f6742eb780ad4a`。OVERALL_RESULT は WARNING。22 PASS、任意の実行ファイル検査が FAIL、必須の DPI 検査が WARNING（[詳細](../store/README.md)）。WACK 合格の条件は未達。ストア署名による更新は未検証。コード変更・抑制追加なし。

## 230. 1.1.0 の GitHub Release と Store への提出（2026-12-13・GitHub Issue #854）

- ADR 0032・ADR 0035・QLT-013。タグ `v1.1.0`（main `356cda9`）で `release.yml` が成功（run 49071699858）。Release は「Latest」でプレリリースの印なし。落とし直した `nene-ledger-1.1.0-windows-x86_64.zip` は添付の SHA-256 と一致し、中の exe は Windows で `NeNe Ledger 1.1.0` を返した。画面の操作は未確認。
- Partner Center の Submission 2 に第 228 節の MSIX（SHA-256 `04796b57…bb369` をアップロード直前に再照合）を上げ、Validated。日英の掲載を保存後に読み戻し、文 4 種と機能 18 項目が原稿と一致、画像 8 枚がバイト列で一致。15:28:13（JST）に提出し、表示は「Update in certification」。
- WACK は第 229 節のまま WARNING で、合格の条件は未達。認定の結果、ストア署名による更新、ストアからの起動は未検証（[詳細](../store/README.md)）。コード変更・抑制追加なし。

## 231. 1.1.0 の Store での公開（2026-12-13・GitHub Issue #857）

- ADR 0035・QLT-013。15:57（JST）に Partner Center の概要が「Your latest product is now available on Microsoft Store」、Store presence が Submission 2。公開カタログの `LastUpdateDateUtc` は `2026-12-13T06:45:35Z`、日本語の掲載の文に 1.1.0 の語（Vim・見本の表）を確認。
- 配られている包みの版、ストア署名による更新とインストール・起動は未検証（[詳細](../store/README.md)）。WACK 合格の条件は未達のまま。コード変更・抑制追加なし。

## 232. 行番号と列見出しの印で跳ぶ（イージーモーション・2026-12-13・GitHub Issue #861）

- NAV-07・FR-026・ADR 0044・ARC-011。Vim の NORMAL で `\\` の後に `j` `k` `w` `b` `l`。印はセルに出さず、行番号の欄と列見出しの右端にだけ出す。行 → 列の順に選ぶ。
- `cargo test -p nene-ledger-application -- easy_motion jump_labels a_label_of` は 7 件成功（印が重ならず頭も重ならない・近い順に短い・行の後に列・2 文字の絞り・当たらない鍵・1 つなら即跳ぶ・印がセルに出ない・はみ出す列の札が窓の中）。`cargo test -p nene-ledger vim_easy` は 1 件成功（`\\js` `\\ks` `\\w` `\\lgs`・当たらない鍵・Esc・行だけで止める・`` ` ` `` で戻る）で、単独 40 回の繰り返しでも全部成功。
- `make lint`・`make lint-windows`・`cargo fmt --all -- --check`・`make conformance`（714 ファイル）・`make doc-check` が成功。抑制追加なし。関数の長さと複雑さの上限は、関数を分けて守った。
- application の全試験は 703 成功・5 失敗、`make test-windows` も application は同じ 5 失敗。この 5 件は変更前の main でも落ちる（別の作業木で確かめた・GitHub Issue #862）。`nene-ledger` の `row_query_table_uses_edits_and_returns_to_original_order` はときどき落ちる（GitHub Issue #863）。どちらもこの変更の外。
- QLT-013。X11（Xvfb）と Windows の exe（release・専用の設定と架空の CSV）で、`\\l` の印（行番号 6 つ・列見出し 6 つ）、行の印の後に列の印だけが残ること、列の印で右端の列へ跳ぶこと、`\\j` の印、Esc で消えることを画面で見た。終了後の CSV は開く前とバイト列が同じ。最初の X11 の画面で、見出しの左に置いた札が列の名前の頭を隠し、札の字が「…」になったので、札を右端に移して字を省略しない形に直した。Windows で右端の列の札が窓の外に出たので、窓の中に収めた。人の手での使い心地と IME がオンのときの鍵は未確認。

## 233. カーソルの枠の動き（2026-12-13・GitHub Issue #860）

- VIEW-18・FR-026・ADR 0045・ARC-007・ARC-011。1 つのセルから別のセルへ動くと、カーソルの枠が伸びてから縮む形で動き、行番号と列見出しの強調が一緒に滑る。既定はオフ。経った時間は合成ルートが時計の口（`MotionClock`）で測り、core と application は時刻を読まない。
- `cargo test -p nene-ledger-core focus_motion` は 4 件成功（始めと終わり・進む向きの辺が先・どの辺も戻らず 2 つのセルの外に出ない・ease-out）。`cargo test -p nene-ledger-application` は 707 成功・5 失敗で、5 件は変更前の main でも落ちる別件（GitHub Issue #862）。足した試験（動き始める条件 2 件・途中の描画 1 件・設定ファイルの版 5 が 1 件）は成功。`cargo test -p nene-ledger` は 152 件成功（試しの時計で動きが進み、OS が止める設定では動かない）。`make test-windows` は application の同じ 5 件のほかは成功。
- `make lint`・`make lint-windows`・`cargo fmt --all -- --check`・`make conformance`（722 ファイル）・`make doc-check` が成功。抑制は Windows の `SystemParametersInfoW` の `#[expect(unsafe_code)]` 1 つ（RS-010・adapters-windows）。関数の長さと真偽の項目の数の上限は、動きの状態を `FocusTrack` に切り出し、切り替えを合成ルートの意図（`RootCommand`）にして守った。
- QLT-013。動きをオン・300 ミリ秒にした専用の設定（X11 は `XDG_CONFIG_HOME`、Windows は `APPDATA` を確認用のフォルダへ向けた）と架空の CSV で、X11（Xvfb）と Windows の exe（release）の両方で、End・Ctrl+Home・↑ の直後の画面を撮り、枠が 2 つのセルの間に伸びていること、行番号の強調が 2 行にまたがる途中にあること、列見出しの強調が枠と同じ幅にあること、0.6 秒後にはいつもの描き方に戻ることを見た。X11 では、空の設定から F1 →「animation」→ Enter で「カーソルの枠の動き: オン」と知らせが出て設定ファイルが版 5（`focus_motion = on`・`focus_motion_time = 120`）になり、もう一度選ぶと版 1 に戻ることも見た。開発機の実際の設定ファイルは変えていない（試験の後も `version = 1` のまま）。
- 見ていないこと: 手で触った滑らかさ・押し続けのときの見え・Windows の「アニメーション効果」をオフにした実機（試験は試しの時計）・Windows の実画面でパレットから切り替えること・1.1.0 の exe が版 5 の設定を読めないときの知らせの文面。

## 234. main で落ちていた application の試験 5 件（2026-12-13・GitHub Issue #862）

- QLT-001・QLT-012。`cargo test -p nene-ledger-application` が main で 5 件落ちていた。別の作業木で 3 つのコミットを走らせて絞った: `1466937`（12-08）は 672 件成功、`abe08c4`（12-12）は 691 件成功、`b90f0f9`（12-12・左下の Basic / Vim の切り替え・GitHub Issue #838 の変更）から 5 件失敗。
- 原因は試験の期待が古いこと（製品の描画は意図どおり）。切り替えが状態の行の左の幅 104 を使い、選んでいるボタンをカーソルの色、選んでいないボタンをタイトルバーの色で塗る。同じ変更で、詳細ペインの本文の左の帯は、直している間だけカーソルの色になった。試験 5 件の期待（状態の行の文の位置と「…」・塗りの数・帯の色）を今の画面に合わせた。製品のコードは変えていない。
- 直した後は `cargo test -p nene-ledger-application` が 712 件成功・失敗 0。`make lint`・`cargo fmt --all -- --check`・`make conformance` が成功。
- 気づかれなかった理由: CI の必須 check（`validate-git`）は試験を走らせず、12-12 の PR は対象を絞った試験だけを走らせていた。

## 235. 通常の操作で印を出して飛ぶ（2026-12-13・GitHub Issue #859）

- NAV-07・ADR 0044 の補足。パレットの「印を出して飛ぶ」（6 言語）が、通常の操作でも Vim でも `\\l` と同じ印を出す。アプリ内の Vim ガイドの表に印の鍵を載せた。
- `cargo test -p nene-ledger` は 153 件成功（`labels_jump_from_the_palette_in_basic_mode`: 行の印と列の印で跳ぶ・Esc と当たらない鍵で動かない）。`cargo test -p nene-ledger-application` は 712 件成功、`-p nene-ledger-core` は 335 件成功。`make lint`・`make lint-windows`・`cargo fmt --all -- --check`・`make conformance`・`make doc-check` が成功。抑制追加なし。
- QLT-013。X11（Xvfb・日本語）の通常の操作で、F1 →「easymotion」→ Enter で行番号 6 つと列見出し 6 つに印が出て、`g`・`d` で 5 行目の 3 列目へ移り、字がセルに入らないことを見た。F1 →「vim」の表の末尾に「行と列の印を出して飛ぶ」の行があることを見た。
- 施主が Windows の実機で main `e77c4aa` の exe を触り、イージーモーション（Vim の `\\`）に「すごいいと思う」、カーソルの枠の動きに「とてもいいと思う」（2026-12-13・伝聞ではなく本人の発言。細かい項目ごとの確認ではない）。通常の操作の入口は、施主の実機ではまだ。

## 236. Microsoft Store 1.2.0 更新候補（2026-12-13・GitHub Issue #869）

- ADR 0035・QLT-013。製品 1.2.0 → MSIX 1.2.99.0。アプリのソースは main `c6f7814` に版の番号だけを足したもの。`make msix-check`（28 例・引数 2 例・現行版）と `make msix` が成功。MSIX の SHA-256 は `7662659eaf9922b1243106fccfc4dc51c0ad7f4be60f96c5b466cc67db8f20bb`。
- `unzip -t` が成功。収録ファイル名 17 件は 1.1.99.0 と一致。中の exe はビルド出力とバイト単位で一致（SHA-256 `ad4ff2bd585e3bdc988f2ff84f744cf22aee7a9fa2b34d98f53258692ab75c28`）。
- 同じ exe を Windows で起動し、日英の見本で、パレットの「印を出して飛ぶ」の印・列見出しのメニュー・数量 18 以上の絞り込み（7 / 12 行）・Vim 練習を実画面で見た（配色は `neutral-light`・`tokyo-night`・`lunaperche`・`github-dark`）。日英各 5 画像は 1366 × 768。見本 CSV の SHA-256 は撮影の前後で同じ。施主の設定は使っていない（`APPDATA` を一時のフォルダに替えた）。
- WACK・パッケージ登録下の起動・ストアからの更新は未確認（[理由](../store/README.md)）。提出・公開はこの節の時点でまだ。抑制追加なし。

## 237. 1.2.0 の GitHub Release と Store への提出（2026-12-13）

- ADR 0032・ADR 0035・QLT-013。タグ `v1.2.0`（main `a7834cd`）で `release.yml` が成功し、GitHub Release が Latest になった。落とし直した zip は添えられた SHA-256 と一致し、中の exe は Windows で `NeNe Ledger 1.2.0` と返した。
- Partner Center の Submission 3。包み `NeNeLedger_1.2.99.0_x64.msix`（SHA-256 は第 236 節と同じ・アップロードの直前に再測定）が Validated。日英の掲載の文（説明・新機能・短い説明・製品の機能 20 項目）と画像各 5 枚を、保存の後に開き直したページから読み戻して原稿・ファイルと照合し、全部一致した。
- 2026-12-13 19:34:41（JST）に提出し、表示は「Update in certification」。認定の結果・WACK・ストアからの更新は未確認（[詳細](../store/README.md)）。コード変更・抑制追加なし。

## 238. 式の読みと評価（core・2026-12-13・GitHub Issue #875）

- ADR 0046 の決定 2〜5。XFRM-14・XFRM-17 の中核（段と配線はまだ。FEATURES の状態は変えていない）。core に、分数の数（`ratio`・`round_mode`）と、式の字句・構文・種類の検査・評価（`formula` ほか 13 ファイル）を置いた。依存は足していない。
- `cargo test -p nene-ledger-core` は 357 件成功（うち式と分数は 22 件）。`cargo clippy -p nene-ledger-core --all-targets`・`cargo fmt --all -- --check`・`make conformance`（742 ファイル）・`make doc-check` が成功。抑制追加なし。
- 確かめた値の例：`ROUNDDOWN(100/3*3, 0)` は `100`・`0.1+0.2` は `0.3`・`1&2+3` は `15`・`[コード]="123"` は `00123` の行で偽・`[コード]=123` は真・`[単価]-[値引き]` は値引きが空の行で空（理由は空のセル）・`[単価]-NZ([値引き])` は `1200`・`[単価]*[税率]` は税率が `10%` の行で `120`（`%` を読み替えた印つき）。
- 確かめていないこと：Excel の実機との突き合わせ（丸めと強さの順は、専門家の人物設定の評と手計算による）。10 万行での時間。画面からの操作（段がまだ無い）。

## 239. パレットの「式で列を作る…」の段（2026-12-13・GitHub Issue #877）

- ADR 0046 の決定 1・5・6。XFRM-17 を `実装済み` にした（`確認済み` にはしていない。施主の手での確認と Excel の実機との突き合わせがまだ）。パレットの操作を 1 つ（64 個め）、段の仕事を 1 つ（`ColumnTask::Formula`）、Document に見本（`formula_preview`）と書き込み（`formula_column`）、6 言語の文言（段・読めない理由 16・空になる理由 5・知らせ）を足した。依存は足していない。
- `cargo test -p nene-ledger-application` 718 件・`-p nene-ledger-core` 358 件・`-p nene-ledger` 153 件が成功。`make lint`・`make lint-windows`・`cargo fmt --all -- --check`・`make conformance`（744 ファイル）・`make doc-check` が成功。抑制追加なし。
- Xvfb（1024×640・日本語と英語）：F1 → `formula` → Enter で段が開き、`ROUNDDOWN([#2]*[#3]*(1+[#4]), 0)` を打つと、見本に「結果が空 2 行（空のセル 1, 数として読めない値 1）」「% を数に読み替えた 3 行」と、行ごとの「1,200 ｜ 3 ｜ 10% → 3960」が出た。Enter で単価の右に `計算1` が足され、`3960`・空・空・`2160`・`1058`。Ctrl+S で保存したファイルは、足した列を除くと元のファイルと同じ（`"1,200"` の引用符も同じ）。続けて、足した列と右へずれた列を読む 2 本目の式（`IF([#3]>3000, "big", "small") & LEFT([#1], 2) & [#5]`）で `計算2` が足された。
- Windows の実画面（1200×720・日本語・WSL から `tools/winui.ps1`）：パレットを「しき」で引いて段を開き、日本語の列名の式 `ROUNDDOWN([単価]*[数量]*(1+[税率]), 0)` を字として送って、見本と結果が Xvfb と同じ値になった。
- 10 万行（見出し 1 行 ＋ 99,999 行・4 列・リリースビルド・WSL2 の Xvfb）：Enter から未保存の印が出るまで、約 0.05 秒おきの確認の 7 回目（1 秒未満）。比較の相手を置いた測定ではない（QLT-014 の「速い」は書かない）。
- 確かめていないこと：施主の手での操作（IME で式を打つ手応えを含む）。Excel の実機との突き合わせ。状態の行は、空の数・`%` の数・式の 3 つが並ぶと、幅 1,200 画素の窓で式の後ろが切れる（数は切れない順に並べてある）。

## 240. 式の履歴と、式で作った列の書き直し（2026-12-13・GitHub Issue #879）

- ADR 0046 の補足 1。段の ↑ ↓ で前に書いた式を呼び戻す（窓を閉じるまで・20 本）。式で作った列で段を開くと、その式が入って「書き直す」で開き、Enter でその列だけを 1 手で書き直す。Tab で「右に新しい列」。書き直すときは、その列を除いて列を数える。理由と数の並びを文言の語にした（「空のセル 1 · 数として読めない値 1」）。
- `cargo test -p nene-ledger-application` 724 件・`-p nene-ledger-core` 358 件・`-p nene-ledger` 153 件が成功。`make lint`・`make lint-windows`・`cargo fmt --all -- --check`・`make conformance`・`make doc-check` が成功。抑制追加なし。
- Xvfb（日本語）：`[#2]*[#3]` で作った `計算1` の上で段を開くと、欄に `[#2]*[#3]`、案内に「Enter でこの列を書き直す · Tab で右に新しい列」、見本は「1,200 ｜ 3 → 3600」（`[#3]` は数量のまま）。`*(1+[#4])` を足して Enter で、同じ列が `3960`・空・空・`2160`・`1058.4` になり、列は増えなかった。別の列で段を開いて ↑ で、直前の式が欄に戻った。
- Windows の実画面（1200×720・日本語・`tools/winui.ps1`）：`[単価]*[数量]` で作った列の上で段を開き、`*(1+[税率])` を足して Enter。知らせは「式の列を書き直しました（3 行 · Ctrl+Z で戻す） · 結果が空 2 行（空のセル 1 · 数として読めない値 1） · % を数に読み替えた 3 行 · 式: …」。単価の列で段を開いて ↑ で `[単価]*[数量]*(1+[税率])` が戻り、見本が出た。
- 確かめていないこと：施主の手での操作。書き直しを Ctrl+Z で戻した後の覚え（新しい式のまま・ADR の「残ること」）。履歴は窓を閉じると消える（GitHub Issue #880）。

## 241. 式の段で列の名前を補完する（2026-12-13・GitHub Issue #883）

- ADR 0046 の補足 2。`[` の後に列の候補を見本の所に出し、Tab でいちばん上の候補を入れて `]` を閉じる。絞り込みは打った字そのもの（前から・途中）で、特定の言語の読みに頼らない。文言は 6 言語（「Tab で {0} を入れる」）。
- `cargo test -p nene-ledger-application` 726 件・`-p nene-ledger-core` 360 件・`-p nene-ledger` 153 件が成功。`make lint`・`make lint-windows`・`cargo fmt --all -- --check`・`make conformance`・`make doc-check` が成功。抑制追加なし。
- Windows の実画面（1200×720・日本語・`tools/winui.ps1`）：段で `[` を送ると「Tab で [品名] を入れる」「[単価]」「[数量]」「[税率]」。`価` を送って Tab で欄が `[単価]`、続けて `*[数` と Tab で `[単価]*[数量]` になり、見本が「1,200 ｜ 3 → 3600」に戻った。Enter で `計算1` が足された。
- 確かめていないこと：施主の手での操作（IME の確定前の字では候補は動かない。確定した字で絞る）。X11 の実画面（同じ core と application を通る。試験は通った）。列が多い表（候補は見本と同じ 6 行まで）。

## 242. 1.2.0 の Store での公開（2026-12-13・GitHub Issue #886）

- ADR 0035・QLT-013。施主の知らせの後、22:14（JST）に Partner Center の概要が「Congrats! Your product is now updated.」「Your latest product is now available on Microsoft Store」、Store presence が Submission 3。
- 公開カタログ、配られている包みの版、ストア署名による更新とインストール・起動は未検証（[詳細](../store/README.md)）。WACK はこの版では走らせていない。コード変更・抑制追加なし。

## 243. 式に名前を付ける・式のファイルの形（2026-12-13・GitHub Issue #888）

- ADR 0046 の補足 3（施主の決定：式を別のファイルに手で出す）。段に `名前 = 式` と打つと新しい列の見出しがその名前になる。式のファイルの形（1 行に `列の名前 = 式`）と、Document の書き出す中身・読み込んで右の端に列を足す入口を置いた。画面の入口とファイルの読み書きは #889（planned）。
- `cargo test -p nene-ledger-core` 363 件・`-p nene-ledger-application` 729 件・`-p nene-ledger` 153 件が成功。`make lint`・`make lint-windows`・`cargo fmt --all -- --check`・`make conformance`・`make doc-check` が成功。抑制追加なし。
- 知らせの語は `NoticeSheetWord`（6 語）に分けた（列の知らせの `match` が関数の行数の上限を超えるため）。6 言語。
- 確かめていないこと：実画面（段に名前つきの式を打つ流れは #889 の実画面の確認で一緒に見る）。式の欄の見本の文（`税込 = ` を足した）が欄の幅に収まるか。

## 244. 式を書き出す・式を読み込む（2026-12-13・GitHub Issue #889）

- ADR 0046 の補足 3。パレットの「式を書き出す…」「式を読み込む…」と、ファイルを選ぶ画面（Windows）、ファイルの読み書き（両方のアダプターの `formula_file`）を置いた。操作は 66 個。
- 実画面で見つけて直したこと 2 つ：書き出す並びを表の列の順にすると、後の式（`Tax = …[Total]…`）が先に来て読み込めない → 式を作った順にした。`[#2]*[#3]` は列を足すと別の列を指す → 覚えるときに、名前で決まる列は名前に直す（`[単価]*[数量]`）。
- `cargo test`：core 364 件・application 729 件・adapters-x11 10 件・app 155 件が成功。`make test-windows`：app 156 件・adapters-windows 14 件・ui-win32 27 件ほか全部成功。`make lint`・`make lint-windows`・`cargo fmt --all -- --check`・`make conformance`・`make doc-check` が成功。抑制は ui-win32 の `choose_formula_file`（`GetActiveWindow`）と、`open_dialog` へ移した `GetOpenFileNameW` の `#[expect(unsafe_code)]`（RS-010・ADR 0002 の 4）。
- Xvfb（X11）：`Total = [#2]*[#3]` と、その左に `Tax = ROUNDDOWN([Total]*1.1, 0)` を作って「式を書き出す」→ `calc.formulas.txt` は `Total = [単価]*[数量]`・`Tax = ROUNDDOWN([Total]*1.1, 0)` の順。別のフォルダの同じ CSV で「式を読み込む」→ 右の端に Total（3600・空・空・2000・980）と Tax（3960・空・空・2200・1078）。Ctrl+S で保存した CSV は元の 4 列＋2 列で、元の列の字は同じ（`"1,200"` の引用も残る）。書き出した側の CSV は元とバイト列が同じ。
- Windows の実画面（1200×720・日本語・`tools/winui.ps1`）：`金額 = [#2]*[#3]` と `税込 = ROUNDDOWN([金額]*1.1, 0)` を作り、「式を書き出す…」で OS の画面（題「式を書き出す先を選ぶ — NeNe Ledger」）が出て、既定の名前のまま保存 → `calc.formulas.txt` ができ、知らせは「式を 2 本書き出しました」。別の表で「式を読み込む…」（題「読み込む式のファイルを選ぶ — NeNe Ledger」）からそのファイルを選ぶ → 金額と税込が右の端にでき「式のファイルから 2 列を足しました（Ctrl+Z で戻す）」。CSV そのものを選ぶと「式のファイルの 1 行目を読めません（「名前 = 式」の形にしてください）」で、列は増えない。式の欄の見本の文（`式（例: 税込 = ROUNDDOWN([単価]*110%, 0)）`）は欄に収まった。
- `tools/winui.ps1` に `dialog:name=<道筋>`（開く画面のファイル名の欄に道筋を入れる）を足した。保存の画面のファイル名の欄には効かない（欄の作りが違う）。
- 確かめていないこと：施主の手での操作。Windows で、開いている表のファイルそのものを書き出す先に選んだときの画面（OS の上書きの確認が先に出る。断る所は app の単体テストで、Windows でも通った）。英語ほか 5 言語の画面の見え（文言の表の試験は通った）。1 MB を超える式のファイル（アダプターの単体テストだけ）。

## 245. 並べ替え後の全選択コピーの試験（2026-12-14・GitHub Issue #863）

- FR-009・FR-010・QLT-001・QLT-012。変更前の `cargo test --locked -j1 -p nene-ledger row_query -- --test-threads=2` は4件成功。行の処理が終わっても、索引の完了を受け取るまでは `Document::copy_request` が末尾までのコピーを保留する（`CopyAwaitsIndex`）。
- 順序を固定するため、試験の `query_table` で一時的に `refresh_row_query` だけを呼んだ。`cargo test --locked -j1 -p nene-ledger row_query_table_uses` でコピーが None になり失敗。全選択の直前に通常の refresh で索引の Finished を待つと、同じ順序で1件成功。期限は5秒で、超過時に索引の状態を表示する。
- 順序を固定する変更を除き、冒頭のコマンドで4件成功。表示順・編集値・解除後の位置・原本の不変性の検査を維持した。`git diff --check` 成功。製品コードは変更せず、Windows は未実施。

## 246. 日本語の保存で読み戻すと変わる文字（2026-12-14・GitHub Issue #895）

- M2・JP-02・SAVE-04・FR-003・ADR 0036・QLT-001/012。store の `japanese_roundtrip_warns_for_every_changed_scalar` は Shift_JIS と EUC-JP それぞれで全 1,112,064 Unicode スカラー値を1字ずつ `encoded` に渡す。書けたものを同じ符号化表で復号し、置換がなく、実際に変わる字を core の `first_risk_in_checked` がすべて検出することを確かめる。
- 両方で変わったのは U+00A5 → U+005C、U+203E → U+007E、U+2212 → U+FF0D の3つだけ。EUC-JP は書けて変わらない字への警告も0。Shift_JIS は別の写像への警告もあるのでこの制約を課さない。符号化できない文字、他のソフトでの復号、画面、Windows 実機は対象外。
- `cargo test --locked -j1 -p nene-ledger-store japanese_roundtrip` は1件成功（2.41秒）。`cargo clippy --locked -j1 -p nene-ledger-store --tests --no-deps` で入れ子の深さを指摘され、文字コードごとの照合を関数に分けて同じ検査に合格。`cargo test --locked -j1 -p nene-ledger-store --lib japanese_roundtrip` は1件成功（2.30秒）。時間はデバッグ用試験の実行時間。製品変更・抑制なし。

## 247. 短い読み取りと保存途中のエラー（2026-12-14・GitHub Issue #897）

- M2・FR-003・KEEP-02・SAVE-01・ADR 0025・QLT-001/012。既存の早い EOF の試験に加え、原本の読み取り口だけを差し替え、実ファイルに `1,` を足す保存を検証した。UTF-8 の「日本」と CRLF を2バイトずつ返し、文字の途中で1回だけ失敗させた。
- Interrupted は位置 0, 2, 2, 4, 6, 8 と読み直し、期待した全バイトと一致。PermissionDenied は位置 0, 2 で止まり、Read が同じエラーを返し、原本が全バイト一致。どちらも一時ファイルは残らなかった。OS の権限自体の変更や Windows 実機での試験はしていない。
- `cargo test --locked -j1 -p nene-ledger-store --test saving short_reads` は1件（2条件）成功。`cargo clippy --locked -j1 -p nene-ledger-store --test saving --no-deps` と `git diff --check` 成功。製品変更・抑制なし。

## 248. 索引待ちの切り出し（2026-12-14・GitHub Issue #900）

第245節の試験が #899 の Clippy で複雑度11（上限10・RS-011）と判明。5秒の期限と失敗時の状態表示を含む待ちを `finish_index` に分けた。`cargo test --locked -j1 -p nene-ledger row_query_table_uses` 1件と `cargo clippy --locked -j1 -p nene-ledger --tests --no-deps` が成功。製品変更・抑制なし。第245節の順序固定実験は待ちの内容が同じため再利用した（QLT-012）。

## 249. 式の列候補を上下キーで選ぶ（2026-12-14・GitHub Issue #899・親 #885）

- FR-011・XFRM-17・ARC-001/004/011・RS-018・QLT-008/012/013・ADR 0046。候補検索を見本と補完で共有し、候補の総数までパレットの選択を動かす。表示枠の先頭には選んだ列と Tab の案内を置く。候補がないときの履歴、Tab で書く先を替える操作は維持。
- 編集時に置換範囲が構造体の欄まで広がりコンパイルに失敗。元のファイルから対象のメソッドに絞り直した。`cargo test --locked -j1 -p nene-ledger-application --lib formula -- --test-threads=1` 16件、同じ対象の `-- candidate --test-threads=1` 10件成功。後者には他の候補の試験も含む。
- `cargo test --locked -j1 -p nene-ledger-application -p nene-ledger formula_candidates -- --test-threads=1` 2件成功。見本2行で4列を移動して両端・絞り込み・削除・補完後の履歴復帰を確認。app では8列の表で `2*[` に ↓ 7回、案内は [h]、Tab 後は `2*[h]`。取消後も原本は同じ。
- `cargo clippy --locked -j1 -p nene-ledger-application -p nene-ledger --tests --no-deps` はコメントの識別子の引用、別件 #900、試験の反復回数の型を修正後に成功。型を明示した app の `cargo test --locked -j1 -p nene-ledger formula_candidates` は1件成功。3ファイルの rustfmt --check と git diff --check 成功。抑制・スキーマ変更なし。Linux の意図入力までで OS の実キー・Windows 画面は未確認。
- アプリの試験を取消から確定と履歴の検査まで延ばし、同じ app の試験1件成功。保存前の原本一致も確認。`cargo build --locked -j1 -p nene-ledger` 後、Xvfb の Unix 接続に失敗し、TCP での初回の窓探しも期限切れ。localhost と xwininfo で窓を特定し、英語の X11 画面を xdotool で操作。F1 → formula → Enter → `Total = 2*[` → ↓ 7回 → Tab で [h]、見本に 8 → 16・9 → 18。起動直後は確定しても列が増えず、保存を2秒待っても同じ。確定直後の画面と補完なしの直接入力でも確認（#902）。先に右・左を押すと Ctrl+S で a の右に Total と 16・18 が入り、他の8列は元のまま。仮想画面を閉じたときに接続終了の通知あり。

## 250. 表を開いて最初の操作で列を作る（2026-12-14・GitHub Issue #902）

- XFRM-17・EDIT-08・FR-011・ARC-001/004・QLT-008/012/013・ADR 0033/0046。第249節の X11 の失敗を調査。操作前の表では窓が未設定で、パレットでの列の確定や合成ルートの複製は `Document::apply` を通らず `column_input` などが処理を終了していた。窓の記録を `Document::remember_window` に集め、列の確定と合成ルートの操作でも現在の窓を記録する。
- アプリの試験で入力済みの表を開いた直後の表に差し替えると `cargo test --locked -j1 -p nene-ledger formula_candidates` が失敗（確定した式の履歴が空）。修正後 `cargo test --locked -j1 -p nene-ledger -- formula_candidates duplicating_columns_before_moving --test-threads=1` 2件成功。初手の列の複製と取り消し、式の確定と履歴、保存前の原本の不変性を確認。
- `cargo clippy --locked -j1 -p nene-ledger-application -p nene-ledger --tests --no-deps` は settle が63行で失敗。窓を columns_entered に渡してその中で記録し、同じ検査と式の試験1件が成功。複製の経路は変わらず結果を再利用。対象の rustfmt --check と git diff --check 成功。抑制なし。
- `cargo build --locked -j1 -p nene-ledger` 後、Xvfb（英語・1024×640）で第249節と同じ8列のCSVを開き、移動せず F1 → formula → Enter → `Total = 2*[` → ↓ 7回 → Tab → Enter → Ctrl+S。a の右に Total ができ、16 と18 を保存。元の8列と CRLF を含む期待バイト列と cmp で一致。仮想画面の終了時に接続終了の通知あり。Windows 実機と列結合の個別操作は未確認。
- 同じ Xvfb で初手の操作を2種追加した。F1 → split → Enter → `-` → Enter で name の Tokyo-East と Osaka-West が2列ずつに分かれ、元の name と code の 001・002 は不変。別の表では F1 → import formulas → Enter で同名の .formulas.txt の `Total = 2*[b]` を読み、b の右に Total（16・18）を追加。各 Ctrl+S 後に CRLF 込みの期待バイト列と cmp で一致。

## 251. 見出しを押して式に列を入れる（2026-12-14・GitHub Issue #905・親 #885）

- XFRM-17・FR-011・ARC-001/004/011・QLT-008/012/013・ADR 0046。段の外の見出しを header_cell_at で判定し、表示順を表の列へ戻し、式の書き直しで除く列を反映。Tab と同じ insert_reference で末尾への追加と打ちかけの補完を行う。
- `cargo test --locked -j1 -p nene-ledger-application --lib formula_header` 2件成功。共通化とアプリ試験の追加後、`cargo test --locked -j1 -p nene-ledger-application -p nene-ledger -- formula_header formula_candidates typing_a_column_name --test-threads=1` は application 4件・app 2件成功。表示順・重複名の番号・書き直す列・全角括弧・見出しと本体の押し分け・Tab を確認。`cargo clippy --locked -j1 -p nene-ledger-application -p nene-ledger --tests --no-deps` は共通化の前後で成功。対象の rustfmt --check と git diff --check 成功。
- 各版で `cargo build --locked -j1 -p nene-ledger` 後、Xvfb（英語・1024×640）で F1 → formula → Enter → `Total = 2*[` → b の見出しをクリック → Enter → Ctrl+S。a,Total,b,c の順で Total が16・18、元の3列と CRLF を含め期待バイト列と cmp で一致。仮想画面を終了すると接続終了の通知あり。Windows の実機と IME の変換中は未確認。抑制・スキーマ変更なし。

## 252. 全角の閉じ括弧を式と式ファイルで保つ（2026-12-14・GitHub Issue #907）

- FR-003・XFRM-17・ARC-001・QLT-008/012・ADR 0046。半角だけを二重にしていた2箇所を escape_name にまとめた。式ファイルの囲んだ名前でも、式の字句解析と同じく二重の閉じ括弧の2字目を残す。
- 変更前の `cargo test --locked -j1 -p nene-ledger-core --lib fullwidth_brackets` は2件失敗。税］率の参照が Unexpected、書いた式ファイルが2行目で読めなかった。変更後の `cargo test --locked -j1 -p nene-ledger-core --lib -- formula_sheet formula_complete quoted_content_is_kept_as_typed --test-threads=1` は9件成功。税]率と税］率の区別、番号から名前への変換、幅の混在・連続・末尾の括弧の往復を確認。`cargo clippy --locked -j1 -p nene-ledger-core --tests --no-deps` と git diff --check 成功。
- ファイルの版と CSV の保存経路は不変。旧版が不正な形で書いた名前の自動修復はしない。画面・Windows は未実施。抑制なし。

## 253. 見出しと列番号が同じときの参照（2026-12-14・GitHub Issue #909）

- XFRM-17・FR-011・ARC-001・QLT-008/012/013・ADR 0046。見出しが `#2`、空、`#02` の順のとき、2列目の補完が1列目を読むことを `cargo test --locked -j1 -p nene-ledger-core --lib numbered_candidates` で再現。column_reference が番号を作るときは同名の見出しがなくなるまで 0 を先頭に足す。手入力と読み込みの文法は変えない。
- `cargo test --locked -j1 -p nene-ledger-core --lib -- formula_complete numbered_references fullwidth_brackets --test-threads=1` 6件成功。重なる名前・空の名前・同じ番号名の重複を含む7列それぞれで、補完と記憶する式が選んだ列を指すことを解析して確認。`cargo clippy --locked -j1 -p nene-ledger-core --tests --no-deps` と git diff --check 成功。
- `cargo build --locked -j1 -p nene-ledger` 後、Xvfb の英語画面で `#2,,code` の表を開き、式の段で `Total = 2*[` → 2列目をクリック → Enter → Ctrl+S。2列目の8と9から16と18ができ、元の列と CRLF を含む期待出力に cmp で一致。仮想画面終了時に接続終了の通知あり。Windows 未確認。既存の式や列順の異なる表の参照は変更しない。抑制なし。

## 254. 入力中の関数名を補完する（2026-12-14・GitHub Issue #913・親 #885）

- XFRM-17・FR-011・ARC-001/004/011・QLT-008/012/013・ADR 0046。FormulaScanner と FormulaFunction::ALL が名前の判定と候補の正本。列と関数は同じ選択と案内を通る。入力済みの接頭部分を残し、大文字の関数名と開き括弧を入れる。
- `cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-application --lib -- function_candidates formula_function_selection formula_candidates typing_a_column_name --test-threads=1` 4件成功。全9関数、全角・小文字・入れ子・式名・文字列・列名・関数から列の補完への切替を確認。`cargo clippy --locked -j1 -p nene-ledger-core -p nene-ledger-application --tests --no-deps` は試験の変数名の重複を直して成功。core の function_candidates 1件も再確認。対象の rustfmt --check と git diff --check 成功。
- `cargo build --locked -j1 -p nene-ledger` 後、Xvfb の英語画面で F1 → formula → Enter → `Total = ro` → ↓ → Tab → `[b]/3,0)` → Enter → Ctrl+S。8と9から2と3になり、他の列・CRLF 込みで cmp 一致。仮想画面終了時に接続終了の通知あり。Windows 実機・残りの言語の画面は未確認。引数案内とゴーストは #885 に残す。抑制・スキーマ変更なし。

## 255. 式の補完の残りの表示（2026-12-14・GitHub Issue #915・親 #885）

- XFRM-17・FR-020・ARC-004/011・ADR 0046・QLT-008/012/013。配置の助言を受け、入力欄の既存の色と字の送りを使用。候補が入るときだけカーソルの右に描く。Tab と下の候補表示は維持し、IME の変換中は残りを描かない。
- `cargo test --locked -j1 -p nene-ledger-application --lib -- formula_ghost input_caret_uses ime_column_filter --test-threads=1` は4件成功。途中一致の列・英字の大小・全角・送り幅・変換中の非表示を確認。`cargo clippy --locked -j1 -p nene-ledger-application --tests --no-deps` の試験の変数名と入れ子の指摘を受け、幅不足の検査を追加。閉包と関数内の補助関数では深すぎたので試験モジュールの関数に分け、同じ Clippy と `formula_ghost_keeps` 1件成功。抑制なし。
- `cargo build --locked -j1 -p nene-ledger` 後、Xvfb 英語画面で `Total = ro` と ↓ でカーソルの右に薄く `UNDDOWN(`、下に Tab inserts ROUNDDOWN( を確認。Tab で確定し第254節と同じ入力・保存を行い cmp 一致。仮想画面終了時に接続終了の通知あり。Windows の実機と実 IME は未確認。

## 256. 関数の引数の案内（2026-12-14・GitHub Issue #917・親 #885）

- FR-011/034・XFRM-17・ARC-001/004/011・QLT-008/012/013・ADR 0011/0046。式の字句と関数一覧に基づき、式の見本を更新するときに引数の位置を求める。既存のヒント行を使い、各言語で文を組み立てる。
- `cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-application --lib -- active_argument formula_argument_hints every_language_has_the_same_holes every_word_has_a_text formula_function_selection --test-threads=1` は5件成功。全9関数の第1引数を6言語、IF の第3引数を日本語、NZ の第2引数を英語で検査。入れ子、可変長、引数過多、全角、文字列・列名内のカンマ、閉じる前後、文言の穴と補完を確認。`cargo clippy --locked -j1 -p nene-ledger-core -p nene-ledger-application --tests --no-deps` と git diff --check 成功。
- `cargo build --locked -j1 -p nene-ledger` 後、Xvfb 英語画面で `Total = IF([b]>8,ROUNDDOWN([b]/3,` のとき ROUNDDOWN の第2引数、`0),` を続けると IF の第3引数を案内。入力途中の式のエラー表示は残る。最後に `0)` を入れて Enter、Ctrl+S。b の8と9で0と3、全体が CRLF 込みで cmp 一致。仮想画面を閉じたとき接続終了の通知あり。Windows と英語以外の画面は未確認。抑制なし。

## 257. 標本の後ろで読めないバイトを見つけたときの案内（2026-12-14・GitHub Issue #920）

- OPEN-09/10・FR-002/003/023・ARC-001・ADR 0015/0033・QLT-008/012/013。benchmarks 第55節から調査。scan の decode_into で復号器が返していたエラーの有無を Rows で集め、自動で開いた最初の窓で見つけたら既存の ReadingUnsure で知らせる。推定する文字コード、表示の文字、原本、--dump の判定は変えない。追加の原本読み込みなし。
- 変更前 `cargo test --locked -j1 -p nene-ledger malformed_after_sample` で CP932 の通知が None になり失敗。変更後 `cargo test --locked -j1 -p nene-ledger-scan --lib decoding_into` 1件、`cargo test --locked -j1 -p nene-ledger -- malformed_after_sample confident_encodings encoding_uncertainty encoding_and_dialect_uncertainty records_cut_at --test-threads=1` 6件成功。標本後の CP932・EUC-JP・Windows-1252 と、正しい UTF-8（U+FFFD 自体を含む）を区別。バイナリ通知の優先と方言通知の併記も維持。
- `cargo test --locked -j1 -p nene-ledger a_display_cut_or_explicit` 1件成功。1 MiB の表示上限で字が切れる場合と記憶した明示設定では通知を追加しない。`cargo clippy --locked -j1 -p nene-ledger-scan -p nene-ledger --tests --no-deps` と追加後の app の Clippy、対象の rustfmt --check、git diff --check 成功。
- `cargo build --locked -j1 -p nene-ledger` 後、Xvfb 英語画面で ASCII の x を65,536バイト並べてから CP932 の「あいう東京」を置いた CSV に、UTF-8 で開いたことと Ctrl+Shift+P から encoding で選び直せることを確認。仮想画面終了時に接続終了の通知あり。
- 最初の200行で実際に読んだ列だけ。切り詰めた行、後続の行、別の文字コードでも復号エラーにならない誤読は検出しない。Windows 未実施。抑制・スキーマ変更なし。

## 258. 対象を絞った Windows での実行（2026-12-14・GitHub Issue #923）

- QLT-001/012/013。tools/windows-tests.sh の引数を試験名の部分一致（いずれか）として渡し、指定時だけ直列にした。引数なしの対象は従来通り。作業場所を実行ごとに作り、割り当てに成功したドライブだけ外す。組み立て失敗も伝える。Makefile に使い方を追記。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh row_query_table_uses japanese_roundtrip short_reads formula_candidates typing_a_column_name tab_takes_the_column formula_header fullwidth_brackets numbered_candidates function_candidates formula_function_selection formula_ghost active_argument formula_argument_hints every_language_has_the_same_holes every_word_has_a_text duplicating_columns_before_moving malformed_after_sample a_display_cut_or_explicit decoding_into confident_encodings encoding_and_dialect_uncertainty encoding_uncertainty`。組み立て54.87秒。Windows 上で app 9、saving 1、store 1、scan 1、application 10、core 7 の計28件成功（第245〜257節に関連する試験）。
- `bash -n tools/windows-tests.sh` 成功。引数を `'bad name'` にすると開始前に終了2、`definitely_missing_923` にすると全バイナリで一致なしのため終了1。各実行後の専用一時フォルダと subst の割り当ては0件。git diff --check 成功。
- ビルドと exe の転送は対象一式。全件実行、同時実行の競合試験、実画面・IME・倍率・Excel は未実施。抑制・スキーマ変更なし。

## 259. 長すぎる式の字句解析（2026-12-14・GitHub Issue #924）

- XFRM-17・ADR 0046・QLT-008/012/014。FormulaScanner::scan で char を集める範囲を上限に1字足したところまでにした。全角空白1,000字は受け入れ、さらに全角数字を足したときと先頭にも不正な字を足したときは、従来どおり位置1,000の TooLong。
- Linux で `cargo build --locked -j1 -p nene-ledger-core` の開発用ライブラリに同一の小さな Rust プログラムを rustc でリンク。各回別プロセスで `"1".repeat(8*1024*1024)` を作り、Instant で black_box 経由の scan 1回を計時し、/usr/bin/time -f %M で入力も含むプロセスの最大常駐量（KiB）を採取。変更前（9f71e1e）137.708001 / 135.205801 / 128.250501 ms、42,864 / 42,808 / 42,808 KiB。変更後19.0 / 18.3 / 18.1 µs、10,236 / 10,360 / 10,360 KiB。6回とも TooLong 1000。字句解析だけの比較で、貼り付けや画面全体の時間ではない。
- `cargo test --locked -j1 -p nene-ledger-core --lib -- formula_scanner function_candidates active_argument --test-threads=1` 6件成功。core の `cargo clippy --locked -j1 -p nene-ledger-core --tests --no-deps`、rustfmt、git diff --check 成功。Windows での再計測なし。抑制・スキーマ変更なし。

## 260. 全角の比較と列名の区別（2026-12-14・GitHub Issue #927）

- XFRM-17・ADR 0046・QLT-008/012/013。変更前 `cargo test --locked -j1 -p nene-ledger-core --lib a_plain_left_side` で `１＞＝２` が列名 `１＞` と式 `２` に分かれて失敗。formula_sheet の名前に使えない記号に全角の大小記号も加えた。既存の名前にそれらが含まれるときは式ファイルに角括弧で囲んで書き、元の名前に読み戻す。
- `cargo test --locked -j1 -p nene-ledger-core --lib -- formula_sheet full_width_input --test-threads=1` 7件成功。全角、幅の混在、名前付き比較、式ファイルの往復を確認。`cargo clippy --locked -j1 -p nene-ledger-core --tests --no-deps`、対象の rustfmt --check、git diff --check 成功。
- `cargo build --locked -j1 -p nene-ledger` 後に英語の Xvfb で F1 → formula → Enter、xclip と Ctrl+V で `１＞＝２`、Enter、Ctrl+S。id,name の表の Tokyo と Osaka の2行に Calc 1 が入り、どちらも FALSE。保存した全バイトを cmp で確認。仮想画面終了時に接続終了の通知あり。Windows 画面未確認。抑制・スキーマ変更なし。

## 261. 列から続ける式のひな形（2026-12-14・GitHub Issue #929・親 #885）

- XFRM-17・FR-034・ADR 0011/0046・QLT-008/012/013。デザイン相談で Canvas は利用できず、文章で見本の明示呼び出しと率を決めない案を検討。入力を減らすため、実在する列を式の木で特定し、疑問符と Tab で未完成の式を入れる。空欄の履歴や Tab を奪わない。履歴の永続化と保存済みの式の呼び出しは対象外。
- `cargo test --locked -j1 -p nene-ledger-application -p nene-ledger-core --lib -- formula_templates formula_function_selection every_language_has_the_same_holes every_word_has_a_text the_formula_stage_recalls --test-threads=1` 6件成功。3種類の未完成と完成、名前付き・番号・不明な列・複合式・引用中・列名重複、履歴、6言語の訳と穴。両クレートの `cargo clippy --locked -j1 --tests --no-deps` 成功。
- `cargo build --locked -j1 -p nene-ledger` 後に英語 Xvfb、F1 → formula、xclip で `[Price]?`、Tab、`10%)`、Enter、Ctrl+S。価格100と200から110と220。画面で説明まで挿入すると読めたため Tab の案内を記号だけに付け直し、application で `formula_templates formula_function_selection typing_a_column_name` の4件と Clippy、ビルド成功。次に ↓ ↓ Tab、↓ Tab で Qty をつなぎ1002と2003。保存した CSV はいずれも全バイトを cmp で確認。仮想画面終了時に接続終了の通知あり。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh formula_templates formula_function_selection typing_a_column_name every_language_has_the_same_holes every_word_has_a_text a_plain_left_side fullwidth_brackets_survive length_limit_counts_characters` で Windows 上の application 4件・core 5件成功（#924・#927 の境界を含む）。対象の rustfmt --check、git diff --check 成功。Windows の画面と IME は未確認。抑制・スキーマ変更なし。

## 262. 通常置換の一致位置を順に使う（2026-12-14・GitHub Issue #931）

- M2・FIND-01/02・FR-008・KEEP-01・ADR 0030・QLT-008/012/014。find_query の通常の部分置換を印や表記差と同じ visit_plain_spans_checked に直接つなぎ、最初だけなら書き込み後に走査を終了。途中取消で部分結果を返さない。ASCII だけのセルは畳んだ写しの位置をそのまま使う。
- `cargo test --locked -j1 -p nene-ledger-core --lib find_query:: -- --test-threads=1` が逐次利用で28件、ASCII 対応後は29件成功。幅を揃える検索、後ろの原文と大小の保持、走査の早期終了、先頭・末尾近く・最後の取消を含む。`cargo test --locked -j1 -p nene-ledger-application --lib -- replacing_all_shows_the_count_first replacing_all_can_be_declined replacing_one_rewrites --test-threads=1` は各変更後3件成功。件数と Undo・拒否と中止・次の位置を確認。
- `cargo clippy --locked -j1 -p nene-ledger-core --tests --no-deps` 各変更後、対象の rustfmt --check、git diff --check 成功。同じ 1 MiB のセルを使った18回の計測は benchmarks 第56節。Windows 未実施。抑制・スキーマ変更なし。

## 263. 日本語の通常置換で元の位置を順に求める（2026-12-14・GitHub Issue #933）

- M2・FIND-01/02・FR-008・KEEP-01・ADR 0030・QLT-008/012/013/014。通常検索の範囲は順に現れるので、find_folding の fold_steps と push_folded で元の文字を当たりの終わりまでたどる。正規表現の組は順に現れる限りでないので従来の対応表を残す。非 ASCII の通常部分置換では先に一致を調べる畳み込みを省き、ASCII では不一致のとき写しを作らない。試作の遅れと改善は benchmarks 第57節。
- `cargo test --locked -j1 -p nene-ledger-core --lib -- find_query:: find_folding:: --test-threads=1` 34件、事前照合を省いて find_query 29件、ASCII の照合と空セルの取消を整えて同30件成功。通常部分一致も従来の元位置表から独立に求めた範囲と照合。小文字化で複数の文字になる İ、濁点、末尾までの走査中止を含む。各段階の core の Clippy、対象の rustfmt --check、git diff --check 成功。第262節の application 3件も変更後に成功。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh plain_replacement_can_stop ascii_positions_keep first_replacement_stops bounded_spans_preserve the_first_plain_variant checked_replacement_discards replacing_all_shows_the_count_first replacing_all_can_be_declined replacing_one_rewrites` は Windows 上で core 6件・application 3件成功。画面は未実施。抑制・スキーマ変更なし。

## 264. Windows で編集中に削除共有を拒まれたときの保存（2026-12-14・GitHub Issue #935）

- M2・SAVE-01・FILE-04・FR-007/019・ADR 0025・QLT-008/012/013。app の Viewer の試験で、先頭データセルを 001 から x に変え、読み書きは共有し削除を共有しないハンドルを別に開く。write_blocker は Locked、背景保存終了時に元の全バイトと未保存の編集を維持し、外部変更の確認は出ない。ハンドル解放後は制限なしとなり、同じ表からもう一度保存。見出し・隣の Tokyo・CRLF を保って x だけを反映し、未保存状態が消える。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh saving_after_a_delete_share_lock a_file_opened_without_sharing a_file_held_without_sharing an_unheld_file_is_replaced` は Windows 上で app 1件、store の write_access 1件、adapters-windows 2件成功。共有なしのときの再試行と解放後の置換も確認。
- `cargo clippy --locked -j1 --target x86_64-pc-windows-gnu -p nene-ledger --tests --no-deps`、対象の rustfmt --check、git diff --check 成功。Windows の実ファイルと OS の共有制限を使用。Excel 本体・画面・IME は未実施。製品コード・スキーマ変更、抑制なし。

## 265. 書き込みが終わってから保存を中止する境界（2026-12-14・GitHub Issue #937）

- M2・SAVE-01/02・KEEP-02・FR-007・ADR 0005/0025・QLT-008/012/013。store の SourceBytes::unchanged で試験用の通信路を使い、同期後の再確認に入ってから中止し、再確認を続ける。変更前の `cargo test --locked -j1 -p nene-ledger-store --test saving cancel_before -- --test-threads=1` では既存・新規・計画を渡す既存保存の3件とも Cancelled を期待して実際には保存成功。
- saving の既存・新規で置き換え直前に SaveControl を照会。SaveJob::spawn でも spawn_prepared を使い、先に文字コードを確かめてから監視付きの書き先に計画を流す。中止時に一時ファイルが残らず、元のバイトが変わらないか新規ファイルが無いことを検査。別の試験では rename が済んで処理結果を返す前に中止し、更新内容と成功の印が保たれることを確認。
- `cargo test --locked -j1 -p nene-ledger-store --lib --test saving -- cancel_before save_job background_inspection a_change_while_writing a_source_changed --test-threads=1` 11件、同じパッケージの `--test saving -- cancel_after_replacement a_streamed_plan a_failing_stream a_failed_replacement saving_as_a_new_file the_permissions_of --test-threads=1` 7件成功。store の Clippy 成功後、追加した試験で Result を返す関数内の unwrap と、修正時の map_err の無名の引数を各2件指摘された。通信失敗を名前付きで受けて返し、`cargo clippy --locked -j1 -p nene-ledger-store --test saving --no-deps` と該当試験1件、対象の rustfmt --check、git diff --check 成功。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh cancel_before cancel_after_replacement save_job background_inspection a_change_while_writing a_source_changed a_streamed_plan a_failing_stream a_failed_replacement saving_as_a_new_file saving_after_a_delete_share_lock` は Windows 上で app 1件、saving 16件、store 1件成功。OS の同期や置き換え自体は中断しない。画面未実施。抑制・スキーマ変更なし。

## 266. 別名保存の原本検査中に変わる保存先（2026-12-14・GitHub Issue #939）

- M2・FILE-01・SAVE-11・FR-007・ADR 0025/0028・QLT-008/012/013。試験用 SourceBytes::unchanged で保存先の既存ファイルを変更、または存在しなかったファイルを作成。変更前 `cargo test --locked -j1 -p nene-ledger-store --test saving during_source_check -- --test-threads=1` は2件とも外部変更を期待して実際は4バイトの保存成功。
- 保存先の最終確認を、原本検査・出力の印の取得・権限の引き継ぎの後、中止確認の直前へ移した。失敗時は一時ファイルを破棄。外から書いた全バイトと一時ファイルの残りが無いことを確認した。
- `cargo test --locked -j1 -p nene-ledger-store --test saving -- during_source_check a_change_while_writing a_source_changed saving_as_a_new_file cancel_before cancel_after_replacement a_file_changed_after_opening --test-threads=1` 11件成功。store の Clippy、対象の rustfmt --check、git diff --check 成功。`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh during_source_check a_change_while_writing a_source_changed saving_as_a_new_file cancel_before cancel_after_replacement a_file_changed_after_opening saving_after_a_delete_share_lock save_roundtrip_as_never_refreshes_target_stamp` Windows 上で app 2件、saving 11件成功。
- 保存先の確認と OS の置き換えは不可分ではない。確認後の競合や、印が変わらない更新は検出できない。実画面未確認。抑制・スキーマ変更なし。

## 267. 保存先のハードリンク数（2026-12-14・GitHub Issue #941）

- M2・SAVE-01・FILE-01・FR-007・ADR 0002/0025・RS-010/019・CNF-006・QLT-008/012/013。標準の Windows MetadataExt::number_of_links を rustc の短い例で試し E0658（windows_by_handle）。Microsoft の資料（ADR 0025 末尾）と既存のバインディングを確認。追加依存なし。抑制は adapters-windows の file_replacing::links_of に限って RS-010 の `#[expect(unsafe_code)]` 1件。借用中のハンドルと書き込める構造体を渡し、失敗時は値を使わない。スキーマ変更なし。
- 変更前 `cargo test --locked -j1 -p nene-ledger hard_link_ -- --test-threads=1` では既存リンクのみ成功、書き込み中の追加で失敗。Windows で `bash tools/windows-tests.sh hard_link_before_writing hard_link_added_while` は両方失敗。初版は Linux で app 2件・saving 8件、Windows で app 5件・saving 5件成功。独立の読み取り専用レビューで OS 呼び出しの境界を確認。Windows で待ち時間後の再検査漏れと既定実装の制約を指摘され、製品の FileReplacing で待機後にも調べるようにした。置き換えポートの既定実装だけでは Windows のリンク数は取れない。
- Windows の試験はすべて `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` に続けて対象名を指定。自動再試行の変更後は `hard_link_before_writing hard_link_added_while a_hard_link_added_during_retry saving_after_a_delete_share_lock a_file_held_without_sharing an_unheld_file_is_replaced during_source_check cancel_before save_roundtrip_as_never_refreshes_target_stamp resaving_without_edits` 13件成功。実ファイルの共有違反後、待機の代わりにハンドルを解放してリンクを増やす。両方の名前の元バイトと一時ファイルの新しいバイトが残ることを検査。
- 保存済みの一時ファイルからの再試行にも検査を追加。`cargo test --locked -j1 -p nene-ledger -p nene-ledger-store -p nene-ledger-application -- hard_link_ a_symbolic_link the_permissions_of_the_original during_source_check a_file_changed_after_opening cancel_before a_failed_replacement a_blocked_file_starts --test-threads=1` Linux で13件成功。リンク解放後は同じ編集または残した一時ファイルから保存できる。
- 手動再試行追加後の Windows は `hard_link_before_retry hard_link_before_writing hard_link_added_while saving_after_a_delete_share_lock during_source_check cancel_before a_failed_replacement a_blocked_file_starts` 11件成功。自動再試行のアダプター3件は実装不変で再利用。Clippy の指摘は Unix 側の不要な Result、型のない読み捨て、空の型の参照渡し。修正後はリンク数の判定を application の check_link_count に集約。`cargo clippy --locked -j1 --tests --no-deps` は Linux の app・store・application、Windows ターゲットの同3つと adapters-windows、手動再試行追加後の Windows の app・store で成功。対象 rustfmt --check、git diff --check、`cargo run -j1 --quiet -p xtask --locked -- conformance`（754ファイル）成功。確認と置換は不可分ではない。ネットワークドライブと Windows の画面は未確認。

## 268. Windows の再試行待ちの間に変わる保存先（2026-12-14・GitHub Issue #943）

- M2・FILE-01・SAVE-01・FR-007・ADR 0025・QLT-008/012/013。変更前の `bash tools/windows-tests.sh a_change_during_retry` では共有違反後の待機中にハンドルを解放して別内容を書いたのに置き換えが成功し、試験が失敗した。変更後は自動再試行の直前に store が保存先の印を照合し、確認不能・変更時は停止。置換失敗時の一時ファイルと別の書き手の全バイトを確認した。
- `cargo test --locked -j1 -p nene-ledger -p nene-ledger-store -p nene-ledger-application -- retry_checks_the_original retry_after_external_change hard_link_before_retry a_failed_replacement a_blocked_file_starts during_source_check a_save_failure_is_described --test-threads=1` Linux 8件成功。保存開始時の印を再試行前にも使うこと、外部変更通知と説明が6言語で一致することを検査。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh a_change_during_retry a_hard_link_added_during_retry a_file_held_without_sharing an_unheld_file_is_replaced retry_checks_the_original retry_after_external_change hard_link_before_retry a_failed_replacement a_blocked_file_starts during_source_check a_save_failure_is_described saving_after_a_delete_share_lock` Windows 13件成功。Windows 向け app・application・store・adapters-windows の Clippy 成功。試験追加後に Result 内での assert と入れ子の深さを指摘された。試験の実装をモジュール直下に出し、異なる失敗を返して呼び出し側で検査。Linux で app・application・store の Clippy、対象の rustfmt --check、git diff --check 成功。
- 再試行用の一時ファイルを指定する retry_replace は、その呼び出しより前の変更までは検知しない。印が同じになる変更と、再確認後の競合は残る。実画面未実施。抑制・スキーマ変更なし。

## 269. Windows の子プロセスが使う一時フォルダ（2026-12-14・GitHub Issue #944）

- QLT-001/012/013。第258節の CARGO_TARGET_TMPDIR のほかに、std::env::temp_dir() を使う試験があり、特に file_replacing の固定名が同時実行で衝突し得る。試験用の仮想ドライブに test-temp を作り、試験ごとの cmd.exe でだけ TMP と TEMP をそこへ向けた。Windows の永続設定には触れない。
- `bash -n tools/windows-tests.sh`、git diff --check 成功。`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash -x tools/windows-tests.sh a_change_during_retry a_hard_link_added_during_retry a_file_held_without_sharing an_unheld_file_is_replaced saving_after_a_delete_share_lock resaving_without_edits the_target_state_tells` は Windows 上で app 2件、adapters-windows 4件、store 1件成功。
- 実行専用の作業場所を追跡し、実行中に root/test-temp/nene-ledger-replacing/unheld/t.csv ができたこと、終了後に作業場所自体が消えたこと、前後で独立した cmd.exe の set TMP と set TEMP の出力が変わらないことを確認。同時に2組は起動していない。製品・スキーマ変更、抑制なし。

## 270. 終端改行のない行の後ろに行が続く書き出し（2026-12-14・GitHub Issue #947）

- M2・SAVE-03・KEEP-04/05・JP-05・ADR 0027/0036・QLT-008/012/013。変更前 `cargo test --locked -j1 -p nene-ledger-application --lib unterminated_record -- --test-threads=1` は2件失敗。追加後の4行が3行、移動後の2行が1行になった。write_export で2行目以降の直前に必ず区切りを書き、最後の終端の有無だけは最後に書いた行に従う。
- `cargo test --locked -j1 -p nene-ledger-application --lib -- unterminated_record short_rows_blank_rows exported_tables_read_back edits_row_order short_prefixes_are_not_eof every_row_is_rewritten --test-threads=1` 7件成功。必要時引用・全引用、LF・CRLF の組合せで TSV を読み戻し、セル配列が一致。実ファイル試験の列番号を u64 と書いて E0308、usize に直し `cargo test --locked -j1 -p nene-ledger -- exporting_after_appending a_shift_jis_table_is_exported --test-threads=1` 2件成功。末尾区切り・先頭ゼロ・二重引用符・セル内タブ・日本語の BOM 付き TSV、元の CSV、残るファイル名を確認。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh unterminated_record exporting_after_appending a_shift_jis_table_is_exported short_rows_blank_rows exported_tables_read_back` は Windows 上で6件成功。application・app の Clippy、対象 rustfmt --check と git diff --check 成功。通常保存は別途 #948。画面未実施。抑制・スキーマ変更なし。

## 271. 通常保存で終端改行のない行を別の原本行の前へ移す（2026-12-14・GitHub Issue #948）

- M2・SAVE-01・KEEP-03/04・ADR 0024/0027・QLT-008/012/013。変更前の `cargo test --locked -j1 -p nene-ledger-application --lib -- moved_unterminated --test-threads=1` は3件失敗。LFの空行が消え、編集済み行・列追加時も2行が1行になった。Planner で追加行と原本行に共通の改行補完を使い、空の末尾区間では補わない。補完した CR も既存の空行引用の判断に含めた。
- Linux `cargo test --locked -j1 -p nene-ledger-application --lib -- save_planning:: --test-threads=1` は32件、Windows `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh moved_unterminated rows_added_after_an_unterminated an_edited_blank_row untouched_cells_keep_bom` は6件成功。CR・LF・CRLF の補完、BOM と元の終端の維持を出力バイトで検証。`cargo clippy --locked -j1 -p nene-ledger-application --tests --no-deps --message-format short`、対象 rustfmt --check、git diff --check 成功。
- 保存計画の検証。画面は未実施。引用できない Plain・Backslash の CR 直後の空 LF の制約は ADR 0024 のとおり。抑制・スキーマ変更なし。

## 272. 飛び飛びに残った原本行の保存計画（2026-12-14・GitHub Issue #951）

- M2・BIG-14・SAVE-02・KEEP-03・QLT-008/012/013/014。CellEdits の行別一覧は RowId 昇順なので、列変更のない原本区間では partition_point で先頭を探し、次の区間か追加行に達したら止める。差分収集と対象行での中止確認はそのまま。
- `cargo test --locked -j1 -p nene-ledger-application --lib fragmented_source_only -- --test-threads=1`。Linux で同じ a と LF の256行を全件編集して奇数番（0始まり）を削除し、keep と LF の128行に一致した後に PlanSink::stopped の回数を検査。変更前は33,795回で上限2,048の検査に失敗。変更後は値を読むため一時的に1未満を要求して1,283回を確認し、上限を元に戻した。これは走査中を含む呼び出し回数。実ファイルの保存時間は測っていない。
- `cargo test --locked -j1 -p nene-ledger-application --lib -- save_planning:: --test-threads=1` 33件、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh fragmented_source_only random_row_insertions_and_removals moved_unterminated stopping_while_collecting_edits removed_rows_are_skipped` Windows 7件成功。application の cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。抑制・スキーマ変更なし。

## 273. 追加した行の既知幅を越える編集（2026-12-14・GitHub Issue #952）

- M2・SAVE-01/03/04・KEEP-05・ADR 0027/0036・QLT-008/012/013。変更前 `cargo test --locked -j1 -p nene-ledger-application --lib wide_added_row -- --test-threads=1` は3件失敗。既知3列で追加行の5列目に書いた far が通常保存で欠落、列挿入後は書き出しでも欠落し、絵文字を探す事前検査も0件だった。
- RecordColumns で追加行の編集幅を列の順に写す。列変更のない原本行も同じ列一覧の領域を再利用し、各行の幅だけを借りる。変更直後と、この原本行の複製を省いた後に `cargo test --locked -j1 -p nene-ledger-application --lib -- save_planning:: export_planning:: record_columns:: --test-threads=1` は各51件、application の cargo clippy --tests --no-deps も成功。列の追加・削除・移動、欠落セル、次の短い行、事前検査の1件（0始まりで行1・列5）を確認。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh wide_added_row wide_source_does unseen_wide_tail raw_split_added_rows short_rows_blank_rows record_columns:: random_column_changes` は Windows 11件成功。対象 rustfmt --check、git diff --check 成功。表の差分を直接与えた検証。画面から同じ差分を作る手順は未確認。抑制・スキーマ変更なし。

## 274. 書き出しで長いセルを引用・連結する間の中止（2026-12-14・GitHub Issue #955）

- M2・SAVE-02/03・ADR 0036・QLT-008/012/013。変更前 `cargo test --locked -j1 -p nene-ledger-application --lib export_stops_inside -- --test-threads=1` は失敗。日本語・引用符・LF の組を65,536回繰り返し、6回目の確認で止める書き先に対して、確認回数に届かず成功で458,756バイト渡した。変更後は Stopped で0バイト。core の exported_row_checked は通常保存と同じ written_cell_checked を使い、行への連結でも最大16 KiBごとに確認。引用不能の Unsupported と中止を区別する。
- `cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-application --lib -- row_export:: export_planning:: --test-threads=1` 2+16件成功。追加の `cargo test --locked -j1 -p nene-ledger-core --lib export_can_stop_while -- --test-threads=1` 1件成功。引用までの照会数を測り、連結2回目に中止。両 crate の cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh export_stops_inside row_export:: exported_tables_read_back exporting_after_appending a_shift_jis_table_is_exported a_utf8_table_is_exported` は Windows で core 3、application 2、実ファイル3件成功。引用前のデコード・差分の複製は対象外。Esc からの実時間は未計測。抑制・スキーマ変更なし。

## 275. 余計なセルを消して空の1セルだけが残る行（2026-12-14・GitHub Issue #956）

- M2・OPEN-15・KEEP-04/05・SAVE-01・UNDO-01・ADR 0024・QLT-008/012/013。変更前 `cargo test --locked -j1 -p nene-ledger-application --lib trimming_to_one_empty -- --test-threads=1` は2件失敗。見出し id の後の ,x を TrimExtraCells で直すと終端改行のない行が消えた。直前が CR、対象行が LF でも1行に結合した。
- 1セルだけ残り、そのセルが未編集で引用なしの空なら、既存の written_cell で引用する。テストの窓の寸法を共通化。`cargo test --locked -j1 -p nene-ledger-application --lib -- save_planning:: extra_cells_after_the_header --test-threads=1` 38件成功。再読込2行、Undo 後は原本バイトと一致。空白・引用済みの空・変更値を保持。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh trimming_to_one_empty extra_cells_after_the_header extra_cells_at_the_end trimmed_row_keeps an_edited_blank_row` は Windows 6件成功。application の cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。Document 操作から保存計画まで。画面未実施。引用できない方言の制約は ADR 0024 のとおり。抑制・スキーマ変更なし。

## 276. 式を書き出す先が原本の別名だったときの保護（2026-12-14・GitHub Issue #959）

- XFRM-17・KEEP-02・ADR 0005/0025/0046・QLT-008/012/013。変更前の Linux `cargo test --locked -j1 -p nene-ledger -- formula_write_refuses --test-threads=1` は失敗。テスト表の別名をハードリンクで作ると、元の単価と100が式に変わった。両アダプターで内容を消さずに開き、同じハンドルのリンク数を既存の check_link_count で検査してから長さを0にする。Windows は既存の links_of を crate 内で共有。
- `cargo test --locked -j1 -p nene-ledger -p nene-ledger-adapters-x11 -- formula_file --test-threads=1` 5件成功。Linux の Clippy で items_after_statements を検出し use を先頭へ移動。app と adapters-x11 の cargo clippy --tests --no-deps、adapters-windows の同検査（--target x86_64-pc-windows-gnu）、対象 rustfmt --check と git diff --check 成功。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh formula_file a_hard_link_added` Windows 7件成功。原本と別名の両方で内容を保持し、独立した既存ファイルは短い内容で上書きできた。リンク数確認後にリンクを増やす競合、式ファイル自体の書き込み途中の障害は対象外。画面未実施。抑制の追加・スキーマ変更なし。

## 277. 改行入りの見出しを指す式の読み戻し（2026-12-14・GitHub Issue #961）

- XFRM-17・ADR 0046・QLT-008/012/013。変更前の `cargo test --locked -j1 -p nene-ledger-core --lib multiline_headers_remain -- --test-threads=1` で、改行を含む1列目から空白を含む2列目へ参照が変化した。生成時は改行を含む名前を衝突しない番号へ、手入力の改行入り参照は Formula::parse で解決して同じ番号へ直す。
- `cargo test --locked -j1 -p nene-ledger-core --lib -- formula_complete:: formula_sheet:: --test-threads=1` 12件、application の同コマンドで multiline_header formulas_are_written_out formula_header_ 4件成功。CR/LF/CRLF、同名に見える空白、#1 という見出し、@名前を検証。値10・90・30の表から最初の列の倍を出し、別の同じ構成の表に読み込んでも20。core・application の cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh multiline_header formulas_are_written_out formula_header_ numbered_candidates numbered_references` は Windows 8件成功。番号参照なので列の順が違う表は対象外。旧ファイルに既に空白として書いた名前は復元しない。抑制・スキーマ変更なし。

## 278. 番号を長い見出し名に直す場合の文字数（2026-12-14・GitHub Issue #962）

- XFRM-17・FR-031・ADR 0046・QLT-008/012/013。変更前 `cargo test --locked -j1 -p nene-ledger-core --lib -- long_header_references expanding_numbers --test-threads=1` は2件失敗。読めた式が名前化で TooLong。候補は括弧込みの長さを確認し、式を覚えるときは後続部分の字数を確保して入る参照だけを名前に直す。極端に長い見出しは候補文字列を複製しない。
- 同コマンドの対象を formula_sheet:: formula_complete:: にして14件成功。998字・999字・8,000字の見出し、閉じ括弧の二重化、同じ参照の反復と複数列、1,000字ちょうどと超過を確認。#961 と組み合わせ、手入力の改行入り見出しの番号化でのみ上限を超える場合は、空白を含む別の見出しへ変えず TooLong になるようにし、formula_sheet:: 10件成功。core の cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh long_header_references expanding_numbers a_full_formula multiline_header formulas_are_written_out numbered_candidates` Windows 7件成功。番号は列順に依存。画面未実施。抑制・スキーマ変更なし。

## 279. 式のファイルの行ごとの評価（2026-12-14・GitHub Issue #965）

- XFRM-17・ADR 0046・QLT-008/012/013/014。sheet_cells で結果の置き場を先に確定し、1本評価するたびに参照を1つ足す。FormulaOutcome::into_text で評価結果を移す。単独の式も集計の後に同じ取り出し方にした。計測の全試行は benchmarks 第58節。
- `cargo test --locked -j1 -p nene-ledger-application --lib -- chain_of_sheet_formulas a_formula_writes_one formulas_count_percent a_formula_column_can_be_rewritten rewrites_of_a_formula multiline_header formulas_are_written_out an_unreadable_formula_file --test-threads=1` は8件成功。同じフィルターを `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` に渡し Windows 9件成功。式同士の参照、途中が空の列、単独の式、書き直し、Undo、読めない式を確認。
- core・application の cargo clippy --tests --no-deps で追加試験の整数の型と format! の連結を指摘され、試験を修正後 application 成功。対象 rustfmt --check、git diff --check 成功。式の結果そのものの記憶は必要。画面未実施。抑制・スキーマ変更なし。

## 280. 式の列の位置と通常保存（2026-12-14・GitHub Issue #967・#968）

- XFRM-17・SAVE-01・UNDO-01・ADR 0046・QLT-008/012/013/014。式の作成順と列位置の対応を FormulaMemory で調べ、書き出しと保存後の番号の更新に使う。表の見出しと取り込む名前の重複を集合で確認し、新規の列は同じ列の古い式を探さない。保存の後に追加列の番号が再利用されることに気づき、更新前に `cargo test --locked -j1 -p nene-ledger-application --lib -- saving_keeps_formulas saving_after_removing_a_formula --test-threads=1` で2件失敗。書き直す列の式が消え、消した列の式が新しい空列に現れた。残った列の式だけを保存後の原本の列に対応させた。
- 同コマンドに an_unreadable_formula_file a_formula_column_can_be_rewritten rewrites_of_a_formula formulas_are_written_out a_named_formula chain_of_sheet_formulas を加えて8件成功。1,024本の読み戻しと重複・Undo は benchmarks 第59節と上記テスト。`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh saving_keeps_formulas saving_after_removing_a_formula an_unreadable_formula_file a_formula_column_can_be_rewritten rewrites_of_a_formula formulas_are_written_out a_named_formula a_wide_formula_sheet` Windows 8件成功。application の cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。
- `cargo build --locked -j1 -p nene-ledger` 後に Xvfb・xdotool で a,h の2列とデータ 1,8 / 2,5 に Total = 2*[h] を作り Ctrl+S。式ファイルは無く、CSV の中央列は16と10。F1 の export formulas で初めて式ファイルを作成。2回目は同操作後に式の末尾に +1 を足して再保存し、3列のまま17と11になり、手動出力済みの式は不変。いずれも cmp 成功。Ctrl+Q 後、仮想画面の終了で接続切断のログあり。Windows の操作画面は未実施。表を閉じた後に式を保持しない。抑制・スキーマ変更なし。

## 281. 原本の順と行・列の並びの比較（2026-12-14・GitHub Issue #970）

- EDIT-03・BIG-13/14・KEEP-02・ADR 0024・QLT-008/012/013/014。RowOrder の初期区間を定数にして、同じ定数1個の配列と区間列を比較する。追加した番号の発行履歴は比較しない。最初の行を消した状態、復元、挿入、削除、再挿入で順と番号を確認。単独の測定は benchmarks 第60節。
- `cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-application --lib -- row_order:: column_order:: without_edits_the_whole random_row_insertions random_column_changes wide_added_row --test-threads=1`、同じフィルターで `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` は Linux・Windows とも core 7件と application 6件成功。core の cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。画面未実施。抑制・スキーマ変更なし。

## 282. 消した列の編集を通常保存の計画から除く（2026-12-14・GitHub Issue #972）

- M2・SAVE-01/04・KEEP-03・UNDO-01・ADR 0024/0027・QLT-008/012/013。変更前 `cargo test --locked -j1 -p nene-ledger-application --lib -- removed_added_column_edits removed_source_column_edits --test-threads=1` は2件失敗。追加した後で消した列が Unsupported、引用のない方言で消した原本列が Unwritable。行別の一覧に残す原本行・列を絞り、列操作後は同じ列の位置の有無を再利用する。追加行は従来どおり直接読む。
- core・application の cell_edits:: save_planning:: table_changes:: 42件成功後、Clippy の impl Trait 引数の指摘を受けて型引数に変更し、列の判定の再利用と中止の検査を追加。`cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- cell_edits:: save_planning:: table_changes:: saving_after_deleting_an_edited --test-threads=1` 43件成功。削除列の絵文字が Shift_JIS の事前検査を止めない。実ファイルは UTF-8 で別セルだけを変更し、引用と CRLF を保持。列を戻せば値と引用不能の検査も戻る。
- Clippy で試験の変数名の重複を指摘され、修正中に補助関数名も変えて E0425。呼び出しを戻して該当2件成功。3 crate の cargo clippy --tests --no-deps（修正後は application）、対象 rustfmt --check、git diff --check 成功。`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh removed_added_column_edits removed_source_column_edits saving_after_deleting_an_edited row_collection_can_stop random_column_changes a_removed_row_with_an_unrepresentable` Windows 6件成功。列の判定の記憶は編集した異なる列数に比例。画面未実施。抑制・スキーマ変更なし。

## 283. 追加した行・列の位置と保存（2026-12-14・GitHub Issue #974）

- EDIT-03・SAVE-02/04・BIG-14・ADR 0024・QLT-008/012/013/014。両端から候補を探す方法も試し、実際の番号でずれを1回補正する方法を採用。結果は必ず実際のIDと照合し、合わないときは走査。計測は benchmarks 第61節。
- `cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-application --lib -- row_order:: column_order:: table_changes:: removed_added_column_edits a_wide_formula_sheet --test-threads=1` は Linux 11件成功。ランダム操作後の各行の逆引きも確認。Clippy が試験の入れ子の深さを指摘し補助関数に分け、random_edits_match_a_plain_list 成功。core と app の cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` に上記フィルターと encoding_inspection_maps を渡し Windows 12件成功。追加の実ファイル試験 a_batch_of_added_rows_saves 1件も Windows で成功。最悪時は線形探索。画面未実施。抑制・スキーマ変更なし。

## 284. 指定した表示範囲内の行だけを取り出す（2026-12-14・GitHub Issue #975）

- BIG-12/13・EDIT-03・ADR 0024/0027・QLT-008/012/013/014。RowOrder::slice で全体を複製して前後を削る処理をやめ、重なった区間の必要な部分だけを返す。移動・挿入・削除のある並びで32位置×35件数を row_at と照合し、空範囲・原本末尾を調べずに読む区間・最大の開始位置も検査。単独の計測は benchmarks 第62節。
- `cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-application --lib -- row_order:: row_change:: rows_follow_the_row_order copying_across_a_header deleting_across_header_rows one_undo_takes_back_a_paste --test-threads=1` 初回16件成功。Clippy の入れ子の指摘を受けて区間を飛ばす条件を先に判断し、同16件成功。`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` に同じフィルターを渡し Windows 16件成功。core の cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。画面の描画速度は未測定。抑制・スキーマ変更なし。

## 285. 追加区間の結合と分割（2026-12-14・GitHub Issue #977）

- EDIT-03・UNDO-01・BIG-13・ADR 0024/0027・QLT-008/012/013/014。RowOrder は空区間を除き、隣接する区間を既存の配列上で結合する。分割では大きい側に元の配列を残す。先頭・中央・末尾で1行を消し戻して追加番号の全順序を確認。比較は benchmarks 第63節。
- `cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-application --lib -- row_order:: column_order:: row_change:: column_change:: one_undo_takes_back_a_paste random_row_insertions random_column_changes inserted_columns_are_undone --test-threads=1` Linux 15件成功。Clippy が文書コメント内の dedup_by の表記を指摘し、コード表記にして core の cargo clippy --tests --no-deps 成功。対象 rustfmt --check、git diff --check 成功。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` に同じフィルターと a_batch_of_added_rows_saves を渡し Windows 16件成功。先頭や途中の削除では要素移動を伴う。画面未実施。抑制・スキーマ変更なし。

## 286. 書き込み途中のファイルサイズ上限（2026-12-14・GitHub Issue #979）

- M2・SAVE-01/02・KEEP-02・QLT-008/012/013。Linux の子プロセスだけに RLIMIT_FSIZE を設定し SIGXFSZ を無視して、実ファイルで EFBIG を返させた。予備試験は 1,048,580 バイトの CSV に対し上限 0、1,048,577 で終了値1と Write(FileTooLarge)、全文と同じ上限で終了値0。
- `nice -n 15 cargo build --locked -j1 -p nene-ledger` 成功後、`nice -n 15 python3 tools/check-resave-write-failure.py` 成功。日本語 CRLF、終端改行なしの 1,048,586 バイトに対し上限 0、1 MiB の前後1バイトとちょうど、終端1バイト前の5件が同じ書き込み失敗。毎回原本の全バイト・inode・更新日時が一致。上限を全文と同じにすると同じパスで成功、inode が変わり全バイト一致。6件とも作業ファイル残存なし。git diff --cached --check 成功。
- 空き容量枯渇、同期の失敗、Windows は対象外。製品・抑制・スキーマ変更なし。

## 287. 列操作後の原本取得をバイト数でも区切る（2026-12-14・GitHub Issue #982）

- M2・SAVE-01・KEEP-02・BIG-13/14・ADR 0024/0025/0036・QLT-008/012/013/014。通常保存の列再構築も書き出しと同じ RecordLookup::records_prefix と行数・バイト予算を使う。短い取得の直後から再開し、空か指定区間の終わりで止める。1行ずつ返す試験では削除した行を飛ばし、末尾編集と終端改行なしを維持。実ファイルの比較は benchmarks 第64節。
- Linux `cargo test --locked -j1 -p nene-ledger-application --lib -- save_planning:: export_planning:: --test-threads=1` 56件成功。Clippy が文書表記、試験の整数型・文字列組立て・Result 内の assert と入れ子を指摘。途中の fmt::Write 取込漏れ（E0599）も直し、`cargo clippy --locked -j1 -p nene-ledger -p nene-ledger-application --tests --no-deps` 成功。試験修正後に同じ application の restructured_save_continues 1件、`cargo test --locked -j1 -p nene-ledger -- saving_long_rows_after_column_removal bounded_lookup_continues --test-threads=1` 2件成功。対象 rustfmt --check、git diff --check 成功。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh saving_long_rows_after_column_removal bounded_lookup_continues restructured_save_continues a_stopped_sink_stops_the_plan short_prefixes_are_not_eof random_column_changes moved_unterminated_row_before_source` Windows 7件成功。Windows メモリ未測定。抑制・スキーマ変更なし。

## 288. 選択範囲の追加行の照合（2026-12-14・GitHub Issue #984）

- M2・FIND-01/02/05・ADR 0030・QLT-012/013/014。FindScope の判定専用の写しだけ追加行番号を区間内で整列し、所属を二分探索する。検索は列を辿る前に所属を1回調べる。置換は単独セルでも引き続き行と列の両方を確認。列順と検索方向、選択外の行・列、追加列を含む試験は benchmarks 第65節。
- `cargo test --locked -j1 -p nene-ledger-application -p nene-ledger -- find_scope:: find_completion:: replace_completion:: find_and_replace_are_scoped find_cancellation_tests:: find_fold:: replace_fold:: --test-threads=1` Linux 22件成功。同じフィルターで `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` Windows 22件成功。初回 Clippy が区間を辿る入れ子を指摘し、flatten で整理後 `cargo clippy --locked -j1 -p nene-ledger-application --tests --no-deps`、対象 rustfmt --check、git diff --check 成功。
- 複数区間の走査は残る。表示操作は未確認。抑制・スキーマ変更なし。

## 289. 置換で飛ばした長い行と範囲の境界（2026-12-14・GitHub Issue #986）

- M2・FIND-01/02・ADR 0030・QLT-008/012/013。原本行0と3が短い一致、1と2は各1 MiB + 1バイト。表示順を0,2,3,1に変え、先頭3行を選ぶと、原本の走査区間に含まれる選択外の1まで除外件数に加えていた。Linux `cargo test --locked -j1 -p nene-ledger -- skipped_long_rows_only_count --test-threads=1` で期待1に対し2を再現。ReplaceFold は切り詰め行の計数にも FindScope::covers_row を使う。4行選択なら2、3行選択なら1。置換対象は双方とも0と3。
- `cargo test --locked -j1 -p nene-ledger-application -p nene-ledger -- replace_fold:: find_and_replace_are_scoped a_scoped_find_reads_only replace_completion:: --test-threads=1` Linux 9件成功。同フィルターで `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` Windows 9件成功。両パッケージの cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。画面表示は未検証。抑制・スキーマ変更なし。

## 290. 行を移動した後の値検索（2026-12-14・GitHub Issue #988）

- M2・FIND-01/05・EDIT-03・ADR 0030・QLT-008/012/013。原本の順が 0,2,3,1 になるように移動。Linux で application と app に `cargo test --locked -j1 -p <パッケージ> -- moved_source --test-threads=1` をそれぞれ実行し、検索開始の表示位置1を原本番号2で渡し、表示位置3を期待した当たりも2で返すことを再現。
- FindScope::uses_display_order を計画と照合で共有。値検索で原本の区間が昇順でなくなれば、表示位置で境と候補を比べ、折り返しも同じ順を使う。選択範囲の原本区間は維持。追加・削除だけなら従来の原本順。表示だけの並べ替え・絞り込みは専用の表示位置を優先。構造検査の対象は変えない。
- `cargo test --locked -j1 -p nene-ledger -p nene-ledger-application -- find_fold:: find_completion:: find_scope:: moved_sources_make_find_pass a_scoped_find find_and_replace_are_scoped find_cancellation_tests:: --test-threads=1` Linux 20件成功。Clippy の指摘で試験の入れ子を整理し、照合の試験を背景仕事の結果を返す所まで拡張。塊1・2・100行で前後・境・折り返しを検証。フィルターを `find_fold:: moved_sources_make_find_pass row_query_search_follows_visible_order finding_moves_to_the_next finding_uses_edited structure_navigation_keeps a_find_range` として14件成功。両パッケージの cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` に後者と find_completion:: を渡して Windows 16件成功。原本の順が変わると前方検索でも最初の物理一致で止められず、範囲全体の比較が必要。実画面・巨大表の時間未測定。抑制・スキーマ変更なし。

## 291. 分割前に除外する行が続く間の中止（2026-12-14・GitHub Issue #991）

- M2・FIND-05・ADR 0030・QLT-008/012/013。512 KiB の行を3行とも分割前に除外し、最初の進捗で中止する。Linux `cargo test --locked -j1 -p nene-ledger-scan --test folding -- skipped_records_check_cancellation --test-threads=1` は変更前に期待2行に対し3行まで進んだ。FoldChunk は塊内で除外行の長さを改行込みで累計し、1 MiB に達した行でも既存の中止確認を通す。取消結果を最後まで伝える。既存の塊終端の進捗は維持。
- 同コマンドのフィルターを `skipped_ a_fold_that_is_done a_job_cancelled` として6件成功。Clippy が record_checked の文書表記を指摘、修正後 `cargo clippy --locked -j1 -p nene-ledger-scan --tests --no-deps`、対象 rustfmt --check、git diff --check 成功。`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh skipped_records_ skipped_short_records a_fold_that_is_done a_job_cancelled early_prefilter_keeps` Windows 7件成功。
- 到達した行の末尾までは処理する。個々の読み取りや OS 待ちの時間上限は保証しない。抑制・スキーマ変更なし。

## 292. 一括置換でも分割する前に不一致を判定（2026-12-14・GitHub Issue #989）

- M2・FIND-02/05・ADR 0030・QLT-008/012/013/014。ReplaceFold は全体を取得した行で RecordFold::skips_record から通常検索と同じ FindScope::skips_ascii_record を呼ぶ。編集行や非 ASCII 行、UTF-16、他の部分が置換上限を超えた後はこの除外をしない。切り詰め行は以前と同じ計数処理に届く。連続除外中の中止は第291節。
- Linux の比較試験は benchmarks 第66節。`cargo test --locked -j1 -p nene-ledger -- replace_prefilter_only_skips matching_cells_are_collected edits_removed_rows_and_the_limit skipped_long_rows_only_count find_cancellation_tests:: --test-threads=1` 6件成功。上記と replace_count_preserves_sparse_hits を `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` に渡し Windows 7件成功。app の cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。
- UTF-16 は除外判定の単体確認。画面未検証。抑制・スキーマ変更なし。並行作業への配慮として第61節の比較用コピーも確認し、専用 target の再生成可能な出力のみ cargo clean で解放。

## 293. 1件置換と当たりの印の範囲を共通にする（2026-12-14・GitHub Issue #994）

- M2・FIND-01/02・UNDO-01・ADR 0030・QLT-012/013。範囲の設定後、カーソルを範囲外に置いて1件置換。Linux `cargo test --locked -j1 -p nene-ledger-application --lib -- replacing_one_outside --test-threads=1` で列の外の b2 が x2、行の外の c1 が cx に変わる2件を再現。
- FindArea::includes を強調表示と単独置換で共用。対象外なら編集履歴に加えず、範囲内の次の一致を探す。移動後の1件置換とUndo、行の並びが変わったときの範囲解除も確認。
- 上記フィルターを `replacing_one_ find_and_replace_are_scoped a_find_range found_cells_and_characters substitute` にして Linux 10件成功。同じフィルターで `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` Windows 11件成功。application の cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。試験はカーソル位置を直接設定。実画面での範囲外移動は未検証。抑制・スキーマ変更なし。

## 294. 正規表現の ASCII 検索・強調・置換の一致（2026-12-14・GitHub Issue #996）

- M2・FIND-02/03・KEEP-01・ADR 0030/0031・QLT-008/012/013/014。Linux `cargo test --locked -j1 -p nene-ledger-core --lib -- ascii_regex_inline_case --test-threads=1` で、`(?-i:(?P<key>ABC))` が ABC abc ABC に当たるのに強調範囲が2件とも欠けることを再現。既存の検索が ASCII では元の文字列を正規表現に渡すため、位置の取得と置換も同じ入力を使う。大小の指定を式の途中で変えた場合、名前付きグループ、逆の不一致も確認。長いセルの比較は benchmarks 第67節。
- 同じコマンドで find_query:: 32件成功。Clippy が関数長63行を指摘し、コピーの判定を分けた後に `ascii_regex a_regex_replacement bounded_spans regex_options_and_empty` 6件成功。core の cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。同じ4フィルターと find_cancellation_tests:: で `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` Windows 8件成功。
- ADR 0031 第3節の小文字化の説明と実装には既存の差がある。式はエスケープを保つため小文字化せず、正規表現エンジンの設定で大小を扱う。非 ASCII を含むセルでは従来の畳み込みを維持し、式内の大小の指定の効き方が ASCII だけのセルと異なる場合が残る。抑制・スキーマ変更なし。

## 295. 長さ0の正規表現の一致を飛ばしている間の取消（2026-12-14・GitHub Issue #998）

- M2・FIND-03/05・ADR 0030/0031・QLT-012/013。b が8,192字のセルで a* を探し、6回目の照会から中止を返す。Linux `cargo test --locked -j1 -p nene-ledger-core --lib -- empty_regex_hits --test-threads=1` は変更前に中止に至らず Continue(false) を返した。正規表現の最初の空一致と以後1,024件ごとに既存の中止確認を通す。検索と置換で中止を返すこと、中止なしなら不一致、末尾に aaa があればその部分だけを置き換えることを確認。
- 上記のフィルターを `empty_regex_hits regex_options_and_empty a_regex_replacement ascii_regex_inline_case a_regex_matches_folded` にして Linux 6件成功。同じフィルターと find_cancellation_tests:: で `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` Windows 8件成功。core の cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。各探索そのものの内部は分割しない。抑制・スキーマ変更なし。

## 296. 正規表現で一致した位置を元の表記に戻す（2026-12-14・GitHub Issue #999）

- M2・FIND-01/03・KEEP-01・EDIT-08・ADR 0030/0031/0037・QLT-008/012/013/014。強調範囲の取得は一致が前から並ぶので通常検索と同じ forward_origins を使い、文字ごとの全位置表を持たない。重なる元の字と空の一致は除く。入れ子の捕捉を使う置換は対象外。列分割の条件は全て区別するため元の文字列を直接使う。比較は benchmarks 第68節。
- `cargo test --locked -j1 -p nene-ledger-core --lib -- bounded_spans spans_are_ a_pattern_splits every_split_kind ascii_regex_inline_case --test-threads=1` Linux 7件成功（部分一致で列幅試験1件も選ばれた）。Clippy が入れ子を指摘し空一致の除外を filter に分け、`bounded_spans find_query::tests::spans_are_` に絞り3件成功。core の cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh long_folded_regex_marks bounded_spans find_query::tests::spans_are_ a_pattern_splits every_split_kind ascii_regex_inline_case found_cells_and_characters` Windows 9件成功。画面描画の実測なし。抑制・スキーマ変更なし。

## 297. UTF-16 の列変更で行末を欠かさない（2026-12-14・GitHub Issue #1002）

- M2・SAVE-01・KEEP-02・EDIT-03・ADR 0019/0024/0025・QLT-008/012/013。Linux `cargo test --locked -j1 -p nene-ledger -- utf16_column_removal utf16_edit_and_trim --test-threads=1` で UTF-16LE/BE の列削除2件が失敗。改行を CRLF なら2バイト、LF/CR なら1バイトしか写さず、出力が期待値より4バイト短い。編集と余分な末尾セルの削除だけの場合は成功。
- 参照実装で確定済みの FieldScan::next を Record が保持し、次の読み取り、通常編集・末尾セル削除・列再構築で写す終端、保存計画が次に写す位置に同じ end_with_terminator を使う。UTF-16 の無作為試験で各行の終端と、改行を元の単位で連結した長さを比較。実ファイルは LE/BE、BOM 有無、CRLF/LF/CR 混在、終端改行なし、日本語・引用内改行・絵文字を含め背景保存後の全バイトを比較。
- `cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- utf16_column_removal utf16_edit_and_trim utf16_cuts_the_same_table an_odd_trailing_byte row_writing:: save_planning:: saving_long_rows_after_column_removal --test-threads=1` Linux 53件成功。3パッケージの cargo clippy --tests --no-deps、対象 rustfmt --check、git diff --check 成功。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh utf16_column_removal utf16_edit_and_trim utf16_cuts_the_same_table an_odd_trailing_byte row_writing:: random_column_changes_rebuild trimming_to_one_empty_cell saving_long_rows_after_column_removal` Windows 17件成功。文字コードは試験側で指定。既に壊れたファイルの復旧や自動判別は対象外。Record が保持する値が usize 1個増える。抑制・スキーマ変更なし。

## 298. UTF-16 の索引と範囲の境界（2026-12-14・GitHub Issue #1004）

- M2・KEEP-02・ADR 0017/0019・QLT-008/012/013。範囲の参照試験は TextFormat を受け取り、BOM の位置を考慮し、終端には Record::end_with_terminator を使う。UTF-16LE/BE × BOM 有無 × 索引の塊7/4,096バイト × 7範囲の56条件。2,101行、目印3件、改行混在、引用内改行、日本語・絵文字、終端改行なし。先頭・1,024と2,048の前後・末尾と範囲外でオフセット・長さ・全バイト・終端・行の形とセル値を確認。
- `cargo test --locked -j1 -p nene-ledger-scan --test reading -- utf16_windows_across_marks ranges_match_the_reference literal_reads_on_after --test-threads=1` Linux 5件成功。Clippy が入れ子と as 変換を指摘し符号化関数を引数で渡す形に変更。utf16_windows_across_marks 1件、cargo clippy --test reading --no-deps、対象 rustfmt --check、git diff --check 成功。同じ3フィルターで `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` Windows 5件成功。新規試験はメモリ上の原本。製品・抑制・スキーマ変更なし。

## 299. 通常保存でも原本の読み取りに中止を伝える（2026-12-14・GitHub Issue #1006）

- M2・SAVE-02・BIG-14・QLT-008/012/013。通常保存だけが中止を渡さない ScanLookup::new を使っていた。spawn_saving の編集準備と計画で共用する読み取りに、書き出しでも使う stoppable を適用。中止操作のない --resave はそのまま。既存試験を残し差分で追加。
- 引用内改行を含む2万行・空の索引で末尾の単独取得と先頭4,096行の取得をそれぞれ4回目の照会で中止。途中の行と目印を残さず、新しい読み取りで両方を取得できる。制御したコールバックによる試験で、実画面の中止所要時間は未計測。
- `cargo test --locked -j1 -p nene-ledger -p nene-ledger-scan -p nene-ledger-store -- scan_lookup:: stoppable_window bounded_prefix_cancellation a_cancelled_save_job saving_long_rows_after_column_removal utf16_column_removal utf16_edit_and_trim --test-threads=1` Linux 10件、同じフィルターで `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh` Windows 10件成功。対象 rustfmt --check、cargo clippy --locked -j1 -p nene-ledger --tests --no-deps、git diff --check 成功。抑制・スキーマ変更なし。

## 300. 列変更後の保存で停止した書き先に次の行を渡さない（2026-12-14・GitHub Issue #1008）

- M2・SAVE-02・BIG-14・QLT-008/012/013。32行に列を挿入。最初のコピーで止める試験は前書き0バイトで停止して修正前にも通った。最初の長さが正のコピーで停止させると、後続行先頭のコピー要求は31回。restructured_record の冒頭で停止を確認するようにして0回。空の取得では直ちにループを抜け、最後の行の後は既存の次回取得前または区間終了時の確認を使う。処理中の1行を分割する変更はない。
- `cargo test --locked -j1 -p nene-ledger-application --lib save_planning:: -- --test-threads=1` Linux 41件成功。Clippy の入れ子の指摘を受け、判定を行の処理へ移し、試験の集計に usize::from を使用。再度41件成功。対象 rustfmt --check、cargo clippy --locked -j1 -p nene-ledger-application --tests --no-deps、git diff --check 成功。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh restructured_save_stops restructured_reversed_rows random_column_changes_rebuild columns_added_and_removed_rebuild a_stop_during_a_large_edited_cell saving_long_rows_after_column_removal` Windows 6件成功。後続行の計測は模擬書き先で、経過時間ではない。抑制・スキーマ変更なし。

## 301. 書き出し先頭の U+FEFF を値として残す（2026-12-14・GitHub Issue #1010）

- M2・SAVE-03・KEEP-01/04・ADR 0036・QLT-008/012/013。空行と単独空セルは既に written_row が区別し、画面の書き出しは Doubled を使う。一方、実際の BOM に続けて引用内に U+FEFF を持つ原本から UTF-8（BOM なし、必要時引用）に書き出すと、再読時に Utf8WithBom と判定された。exported_row_at に出力順を渡し、先頭の値が U+FEFF で始まる場合のみ従来の引用処理を指定。単独行の API は位置0として扱う。
- `cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- row_export:: export_planning:: exporting:: --test-threads=1` Linux 28件、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh row_export:: export_planning:: exporting::` Windows 28件成功。exporting_leading_feff_keeps_cell_data_distinct_from_the_bom は原本不変、BOM 有無の再判定と全出力バイト（2行目の両セルも U+FEFF 開始）を照合。3パッケージの cargo clippy --locked -j1 --tests --no-deps、対象 rustfmt --check、git diff --check 成功。通常保存は別経路。抑制・スキーマ変更なし。

## 302. 通常保存の先頭の編集値と BOM（2026-12-14・GitHub Issue #1012）

- M2・SAVE-01・KEEP-01/04・ADR 0024・QLT-008/012/013。修正前は `cargo test --locked -j1 -p nene-ledger -p nene-ledger-application --no-fail-fast -- saving_leading_feff save_planning::tests::leading_feff --test-threads=1` で直接編集、先頭行挿入、先頭列削除後の編集の3件が失敗。先頭が EF BB BF になった。出力先頭の行・列 ID を保存計画が保持し、core の needs_bom_quote を書き出しと共有。先頭以外は従来の引用のまま。実ファイルは再保存して全バイトを照合。
- `cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- save_planning:: leading_feff row_export:: cell_writing:: an_edited_cell_keeps --test-threads=1` Linux 55件、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh leading_feff row_export:: cell_writing:: an_edited_cell_keeps random_column_changes_rebuild` Windows 15件成功。対象 rustfmt --check、3パッケージの cargo clippy --locked -j1 --tests --no-deps（関数の import 整理前後）、git diff --check 成功。未編集のまま先頭へ移るセル、引用できない Plain / Backslash は別途検討。抑制・スキーマ変更なし。

## 303. 未編集セルが移動して BOM になるのを防ぐ（2026-12-14・GitHub Issue #1014）

- M2・SAVE-01・KEEP-01/03/04・ADR 0024・QLT-008/012/013。先頭行と先頭列の削除でそれぞれ UTF-8 の原本から EF BB BF が先頭に出る失敗を moving_feff 2件で確認。保存準備で移動後の先頭セルを確認し、該当時だけ通常の引用処理に渡す。保存成功時の編集値にこの一時差分は含めない。Clippy の複雑度指摘（11/10）で原本セルの取得を分離。
- `cargo test --locked -j1 -p nene-ledger -- moving_feff leading_feff prepared_edits:: utf16_column_removal saving_after_deleting_an_edited_added_column saving_long_rows_after_column_removal --test-threads=1` Linux 15件、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh moving_feff leading_feff prepared_edits:: utf16_column_removal saving_after_deleting_an_edited_added_column saving_long_rows_after_column_removal` Windows 17件成功。対象 rustfmt --check、cargo clippy --locked -j1 -p nene-ledger --tests --no-deps、git diff --check 成功。
- BOM なしの UTF-8 と UTF-16LE/BE を明示し、行・列削除後の全バイトと返る差分が空であることを実ファイルで確認。Plain / Backslash と UTF-8 の該当セル末尾が FF の場合は Unplannable と原本不変を確認。専用の案内画面なし。判別全般や過去に失われた文字の復旧は対象外。抑制・スキーマ変更なし。

## 304. 短い読み取りと割り込みの再試行中に保存を中止する（2026-12-14・GitHub Issue #1016）

- M2・SAVE-02・BIG-14・ADR 0025・QLT-008/012/013。最初の read_at を通信で待機させ中止してから再開。2度目は必ず PermissionDenied を返す試験で、修正前は短い読み取り（1バイト）と Interrupted の両方で再読して失敗。最初の InvalidData は正しく Read。既存・新規ファイルの書き込みに既存の中止判定を渡し、FileSink が読み取りの直前に毎回確認する。既に出た読み取りエラーの優先順位を保つ。
- 試験の通信エラー処理で Clippy が Result 内の unwrap と map_err のワイルドカードを指摘。切断と時間切れを区別するよう修正。対象 rustfmt --check、cargo clippy --locked -j1 -p nene-ledger-store --tests --no-deps、git diff --check 成功。
- `cargo test --locked -j1 -p nene-ledger-store --test saving -- cancelled_refill short_reads_retry cancel_before_ cancel_after_replacement a_cancelled_save_job --test-threads=1` Linux 9件、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh cancelled_refill short_reads_retry cancel_before_ cancel_after_replacement a_cancelled_save_job` Windows 9件成功。中止後は再読なし、原本不変、一時ファイルなし。中止しない場合の割り込み再試行も確認。進行中の OS 呼び出し自体は中断しない。抑制・スキーマ変更なし。

## 305. 保存先が元の文字列を借りられる場合は複製しない（2026-12-14・GitHub Issue #1018）

- M2・SAVE-01/04・BIG-14・QLT-008/012/013/014。既成の保存計画の事前検査に first_unrepresentable を使用。FileSink と従来の encoded は同じ encoded_bytes を使い、所有する必要がある呼び出しだけで所有化する。UTF-8 の既成計画の実ファイル試験は benchmarks 第69節。Clippy の数値型指摘を受け、範囲の下端、次いで上端も i32 と明記。対象 rustfmt --check、cargo clippy --locked -j1 -p nene-ledger-store --tests --no-deps、git diff --check 成功。
- `cargo test --locked -j1 -p nene-ledger-store -p nene-ledger -- japanese_roundtrip_warns encoding_check_can_stop every_encoding_writes unrepresentable_character_follows a_rewritten_cell_is_encoded an_unrepresentable_value_writes a_streamed_plan_writes a_failing_stream_replaces utf16_column_removal exporting_leading_feff --test-threads=1` Linux 11件と別計測 long_utf8_plan 成功。`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh long_utf8_plan japanese_roundtrip_warns encoding_check_can_stop every_encoding_writes unrepresentable_character_follows a_rewritten_cell_is_encoded an_unrepresentable_value_writes a_streamed_plan_writes a_failing_stream_replaces utf16_column_removal exporting_leading_feff` Windows 12件成功。UTF-16 の符号化には引き続き変換用領域を使う。抑制・スキーマ変更なし。

## 306. 既成計画の検査と再生で停止を受ける（2026-12-14・GitHub Issue #1020）

- M2・SAVE-02・BIG-14・QLT-008/012/013。1歩で停止する模擬書き先に、修正前の replay_stops_when_the_sink_refuses_more_steps ではコピーと文字列4,096組の8,192歩がすべて渡った。SavePlan::replay で書き先を確認し、1歩で終了、停止済みへの再生では増えない。SaveJob::spawn の事前検査にも中止判定を渡し、コピー列と Shift_JIS の長い文字列末尾の表現不能文字に到達する前に3回目の照会で停止。中止のない同期保存は従来の結果を保つ。
- `cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-store -- save_plan:: plan_inspection_stops a_streamed_plan_writes a_save_job_writes a_failed_save_job a_cancelled_save_job cancelled_refill an_unrepresentable_value_writes cancel_before_a_planned_replacement long_utf8_plan --test-threads=1` Linux 13件、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh save_plan:: plan_inspection_stops a_streamed_plan_writes a_save_job_writes a_failed_save_job a_cancelled_save_job cancelled_refill an_unrepresentable_value_writes cancel_before_a_planned_replacement long_utf8_plan` Windows 13件成功。対象 rustfmt --check、2パッケージの cargo clippy --locked -j1 --tests --no-deps、git diff --check 成功。呼び出し回数の試験で、待ち時間の保証ではない。抑制・スキーマ変更なし。

## 307. 構造の問題への移動と表示順（2026-12-14・GitHub Issue #1022）

- M2/M3・VALD-01・SORT-01・FILT-02・ADR 0038/0040・QLT-008/012/013。試験の StructureProblem の import を application から core へ修正。原本の本体5行を並べ替え・絞り込みで2,5,3の順に表示。問題の一覧から列数不一致を選ぶと非表示の1番を表示位置と誤認し、正常な2番に留まった。値検索と同じ表示位置対応を用い、問題に一致する行を表示位置で比較。構造検査は見出しを含め、値検索の範囲指定は受けない。原本全体の検査件数は変更しない。
- `cargo test --locked -j1 -p nene-ledger -p nene-ledger-application -- row_query_problem_navigation row_query_search find_fold:: structure_navigation the_next_ragged ragged_navigation structure_checks header_problem --test-threads=1` Linux 15件、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh row_query_problem_navigation row_query_search find_fold:: structure_navigation the_next_ragged ragged_navigation structure_checks header_problem` Windows 15件成功。row_query_problem_navigation_follows_visible_order は一覧から5、順方向3,5、逆方向3,5、表示維持と原本不変を確認。2パッケージの cargo clippy --locked -j1 --tests --no-deps、対象 rustfmt --check、git diff --check 成功。表示順の検索では位置表が表示行数に比例し、原本順で最初の一致では打ち切れない。抑制・スキーマ変更なし。

## 308. 裏へ渡す検索範囲と表示位置の共有（2026-12-14・GitHub Issue #1024）

- M2/M3・FIND-01・VALD-01・FILT-02・QLT-008/012/013/014。FindRun が不変の範囲を Arc で持ち、Document::take_find_pass の戻り値の先頭は Arc<FindScope>。FindFold は既存の所有値も共有値も受ける。表示位置は一意な行 ID の配列に保持し二分探索する。10万行での共有だけ・配列のソート2種の比較は benchmarks 第70節。追加行と原本行が混ざる1,024 ID の順列と非表示を線形照合。
- `cargo test --locked -j1 -p nene-ledger -p nene-ledger-application -- row_query_problem_navigation row_query_search find_fold:: find_scope:: structure_navigation finding_moves_to_the_next_match find_again_needs added_search_and_replace --test-threads=1` と別計測 projected_problem_pass_keeps、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh projected_problem_pass_keeps row_query_problem_navigation row_query_search find_fold:: find_scope:: structure_navigation finding_moves_to_the_next_match find_again_needs added_search_and_replace`。不安定ソート案は両 OS 各20件、最終版は各21件成功。最終版の集計表示が一つ前のログを参照していたため、最終ログの件数と新規試験を直接確認。対象 rustfmt --check、2パッケージの cargo clippy --locked -j1 --tests --no-deps、git diff --check 成功。初回の位置表作成は残る。抑制・スキーマ変更なし。

## 309. 表示順の追加行を検索範囲の位置表で引く（2026-12-14・GitHub Issue #1026）

- M2/M3・FIND-01/02・FILT-02・QLT-008/012/013/014。検索と一括置換の追加行を、表示位置の指定があれば検索範囲の表から、原本順なら区間の位置から列挙する。途中の配列を作らず、表示範囲外の行は仕上げに渡さない。検索と置換の試験変数の名前が重なっていたため Clippy の指摘を受け区別。計測は benchmarks 第71節。
- `cargo test --locked -j1 -p nene-ledger-application -p nene-ledger -- finding_uses_edited_values replacing_all_reaches_added_rows added_search_and_replace row_query_problem_navigation row_query_search find_scope:: replace_completion:: find_completion:: --test-threads=1` Linux 16件と別計測 projected_added_rows_find、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh projected_added_rows_find finding_uses_edited_values replacing_all_reaches_added_rows added_search_and_replace row_query_problem_navigation row_query_search find_scope:: replace_completion:: find_completion::` Windows 17件成功。対象 rustfmt --check、cargo clippy --locked -j1 -p nene-ledger-application --tests --no-deps、git diff --check 成功。追加行の列挙自体は必要。抑制・スキーマ変更なし。

## 310. 一括置換に渡す編集値と置換文字列を複製しない（2026-12-14・GitHub Issue #1028）

- M2・FIND-02・BIG-14・ADR 0030・QLT-008/012/013/014。ReplaceRun に未取得の範囲と置換文字列を組で保持し、take_replace_pass で1回だけ移す。強調に使う問いは確認中も残す。元の表を変えても渡した内容は独立、二重取得なし。計測は benchmarks 第72節。
- `cargo test --locked -j1 -p nene-ledger-application -p nene-ledger -- replacing_all a_replace_completion an_old_replace_completion a_count_stopped added_search_and_replace projected_added_rows_find find_and_replace_are_scoped replace_fold:: replace_completion:: --test-threads=1` Linux 22件と別計測 large_replace_pass、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh large_replace_pass replacing_all a_replace_completion an_old_replace_completion a_count_stopped added_search_and_replace projected_added_rows_find find_and_replace_are_scoped replace_fold:: replace_completion::` Windows 23件成功。件数確認中の強調と確定・取消、遅れて届く結果、選択範囲と追加行を含む。対象 rustfmt --check、cargo clippy --locked -j1 -p nene-ledger-application --tests --no-deps、git diff --check 成功。確認後の Undo 用に必要な値は従来どおり保持。抑制・スキーマ変更なし。

## 311. 文字コードの問題を保存順から表示位置へ直す（2026-12-14・GitHub Issue #1030）

- M2/M3・SAVE-04・FILT-02・SORT-01・ADR 0011/0036/0040・QLT-008/012/013。降順・絞り込み後、原本の本体2番を指定して3番を選ぶ失敗を再現。保存順の位置から visible_line を使い読み込みとカーソル移動を揃える。見出しは file_header で判定。非表示なら選択と表示を保ち問題一覧と同じ行・列番号で案内。文章による表示案のレビューを依頼し、狭い画面でも位置が先に読めるよう既存の案内欄に6言語で追加。Canvas レビューは利用できず、表示幅の実測はしていない。
- `cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-application -p nene-ledger --no-fail-fast -- encoding_inspection_ encoding_issue_navigation encoding_palette_opens every_word_has_a_text every_language_has_the_same_holes row_query_problem_navigation --test-threads=1` Linux 18件成功、英語環境で日本語を期待した新規試験が1件失敗。試験内のパレットだけ日本語に指定し encoding_inspection_uses_visible 1件成功。Clippy が指摘した文書のコード表記と試験の import 位置も修正。対象 rustfmt --check、3パッケージの cargo clippy --locked -j1 --tests --no-deps と修正後の app、git diff --check 成功。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh encoding_inspection_ encoding_issue_navigation encoding_palette_opens every_word_has_a_text every_language_has_the_same_holes row_query_problem_navigation` Windows 19件成功。非表示から表示中への案内更新、前書きと2段の見出し、各言語の引数も確認。抑制・スキーマ変更なし。

## 312. 読み込み上限を超えた式の書き出しを防ぐ（2026-12-14・GitHub Issue #1032）

- XFRM-17・ADR 0046・FR-034・QLT-008/012/013。formula_output_over_the_read_limit_keeps_the_previous_file が修正前は既存ファイルを1,048,576から1,048,577バイトへ上書きして失敗。両 OS の読み書きで core の FILE_LIMIT と fits_file を使い、書き先を開く前に拒否し容量超過を6言語で知らせる。Clippy 指摘で pub use を使わず既存の LIMIT は共通定数を参照。
- `cargo test --locked -j1 -p nene-ledger-adapters-x11 -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- formula_files:: formula_file:: formula_sheet:: every_word_has_a_text every_language_has_the_same_holes --test-threads=1` Linux 18件、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh formula_files:: formula_file:: formula_sheet:: every_word_has_a_text every_language_has_the_same_holes` Windows 18件成功。上限ちょうどの日本語入りファイルを読み戻し、超過で既存内容不変・新規作成なし。対象 rustfmt --check、4パッケージの cargo clippy --locked -j1 --tests --no-deps、git diff --check 成功。書き始めた後の入出力失敗対策は別。抑制・スキーマ変更なし。

## 313. 式で参照した列だけを読む（2026-12-14・GitHub Issue #1034）

- XFRM-17・BIG-14・ADR 0046・QLT-008/012/013/014。Formula::evaluate_with に列番号からセルを読む処理を渡し、既存の配列の入口も同じ式の木を評価。単一列の追加・書き直し時は除外列を飛ばし、原本に編集を重ねる。未選択の IF の枝を読まないことと、短い行の末尾の編集・欠落を確認。最初の Clippy で型別名の重複 E0428 を修正。
- `cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-application -- formula:: formula_eval:: formula_preview a_formula_writes formula_column_can rewrites_of_a_formula formulas_count_percent sheet_formulas a_multiline_header_gives a_wide_formula_sheet --test-threads=1` Linux 17件と別計測1件（benchmarks.md 第73節）、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh wide_formula_uses_only formula:: formula_eval:: formula_preview a_formula_writes formula_column_can rewrites_of_a_formula formulas_count_percent sheet_formulas a_multiline_header_gives a_wide_formula_sheet` Windows 18件成功。対象 rustfmt --check、両パッケージの cargo clippy --locked -j1 --tests --no-deps、git diff --check 成功。同じ列を複数参照すれば都度読む。抑制・スキーマ変更なし。

## 314. 式ファイル適用時に既存列をまとめて集めない（2026-12-14・GitHub Issue #1036）

- XFRM-17・BIG-14・ADR 0046・QLT-008/012/013/014。既存列は単一式と共通の formula_input で読み、追加列は順に積んだ結果から参照。名前と列番号、列末の編集、短い行、結果なしを確認。最初の Clippy で深い分岐を指摘され、checked_sub で既存列と追加列を分けた。
- `cargo test --locked -j1 -p nene-ledger-application -- a_wide_formula_sheet formula_import formulas_are_written_out saving_keeps_formulas an_unreadable_formula_file wide_formula_uses_only a_formula_writes formula_column_can --test-threads=1` Linux 8件と別計測2件（benchmarks.md 第74節）、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh sparse_sheet_on_wide a_chain_of_sheet a_wide_formula_sheet formula_import formulas_are_written_out saving_keeps_formulas an_unreadable_formula_file wide_formula_uses_only a_formula_writes formula_column_can` Windows 10件成功。対象 rustfmt --check、cargo clippy --locked -j1 -p nene-ledger-application --tests --no-deps、git diff --check 成功。全行の書き込み結果は引き続き保持する。抑制・スキーマ変更なし。

## 315. 式の見本は表示する行だけ整形する（2026-12-14・GitHub Issue #1038）

- XFRM-17・BIG-14・ADR 0046・QLT-008/012/013/014。見えている全行を Formula::evaluate_with で評価し、上限以内だけ元の値を最大3列読み出して整形。書き直す列の除外を formula_column_index で書き込みと共通化。initial_shape の説明も定義位置に戻した。0行・1行表示でも空と数値変換失敗を集計。
- `cargo test --locked -j1 -p nene-ledger-application -- the_formula_preview wide_formula_uses_only a_formula_writes formula_column_can rewrites_of_a_formula formulas_count_percent formula_header_renumbers formula_templates_require --test-threads=1` Linux 8件と別計測1件（benchmarks.md 第75節）。Windows は前節の指定が残り10件成功、このうち共通の3件を再利用し `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh limited_formula_preview the_formula_preview rewrites_of_a_formula formulas_count_percent formula_header_renumbers formula_templates_require` で不足の6件成功。対象 rustfmt --check、cargo clippy --locked -j1 -p nene-ledger-application --tests --no-deps、git diff --check 成功。見出し取得の処理量は変わらない。抑制・スキーマ変更なし。

## 316. 幅広い原本行の復号中に中止する（2026-12-14・GitHub Issue #1040）

- M3・SAVE-06・SAVE-04・BIG-14・ADR 0036・QLT-008/012/013。Linux の cargo test --locked -j1 -p nene-ledger-application --lib export_and_inspection_stop -- --test-threads=1 で8,192列の最初の復号後に中止すると、書き出しと検査とも8,192回復号して失敗。Exporter に行の受け手と中止照会を渡し、原本の各列で確認。変更後は両方1回で Stopped、途中の行も検査結果も渡さない。実際の中止の伝達は SaveJob の WatchedSink::stopped と検査のコールバックを確認。visit_rows は従来どおり行の受け手が中止。Clippy で引数の渡し漏れ E0057 と引数過多を直し、行数上限を読み口とまとめた。
- `cargo test --locked -j1 -p nene-ledger-application -p nene-ledger -- export_planning:: exporting:: encoding_snapshot:: --test-threads=1` Linux 31件、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh export_planning:: exporting:: encoding_snapshot::` Windows 31件成功。長い引用値の中止、実ファイル書き出し、検査の位置を含む。対象 rustfmt --check、cargo clippy --locked -j1 -p nene-ledger-application --tests --no-deps、git diff --check 成功。1セル内の復号と追加行の値の収集中は別。抑制・スキーマ変更なし。

## 317. 追加行の値を集める途中で中止する（2026-12-14・GitHub Issue #1042）

- M2/M3・SAVE-01/04/06・BIG-14・KEEP-05・ADR 0024/0036・QLT-008/012/013。追加行の列を順に集める try_added_cells に保存・書き出し・検査の中止を伝え、書き出しでは参照の配列を挟まずに文字列を集める。既存の表示用の入口もこの処理に通す。8,192列を渡して2列目で中止し、呼び出しは2回、部分行を返さない。最初のパッチは文脈不一致で適用せず修正、Clippy の深い分岐の指摘により文字列を必要時だけ作る then に整理。
- `cargo test --locked -j1 -p nene-ledger-application -p nene-ledger -- record_columns:: wide_added_row added_rows_ split_added_row wide_source_does_not_expand ordinary_added_rows a_stopped_sink a_stop_during_a_large_edited_cell exporting_after_appending encoding_inspection_maps_moved --test-threads=1` Linux 26件、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh record_columns:: wide_added_row added_rows_ split_added_row wide_source_does_not_expand ordinary_added_rows a_stopped_sink a_stop_during_a_large_edited_cell exporting_after_appending encoding_inspection_maps_moved` Windows 26件成功。追加行の列順、末尾欠落、途中の空、保存と書き出しの実ファイルを含む。対象 rustfmt --check、cargo clippy --locked -j1 -p nene-ledger-application --tests --no-deps、git diff --check 成功。列番号一覧の準備と1セルの複製中は中止を見ない。抑制・スキーマ変更なし。

## 318. 式の履歴が残る窓と入力を確かめる（2026-12-14・GitHub Issue #1044）

- XFRM-17・ADR 0046 補足1/3・QLT-008/012/013。#880・#885 の事前調査。取消と未解決の列名は履歴を増やさず、確定した名前付きの式は列番号と文字列定数を含む入力のまま保存前の窓で呼び出せる。別の Viewer と開き直した Viewer の履歴は空で原本の内容は不変。調査と未決事項は [式の履歴](../research/2026-12-14-formula-history.md) に記録。実装・設定・スキーマ・抑制の変更なし。
- `cargo test --locked -j1 -p nene-ledger-application -p nene-ledger -- formula_history_keeps formula_recall:: the_formula_stage_recalls --test-threads=1` Linux 4件、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh formula_history_keeps formula_recall:: the_formula_stage_recalls` Windows 4件成功。対象 rustfmt --check、cargo clippy --locked -j1 -p nene-ledger --tests --no-deps、git diff --check 成功。OS の窓操作と別プロセス起動は対象外。

## 319. 短い列名の式ファイルと列参照を往復する（2026-12-14・GitHub Issue #1046）

- XFRM-17・ADR 0046 補足3・QLT-008/012/013。半角・全角の空白、タブ、半角・全角の角括弧と引用符、#、@、半角・全角の等号、数字、英字、漢字の計16字から3字を重複ありで並べた4,096通り。両隣が #2 と #02 の列で column_reference → name_references → encode → parse → Formula::parse → evaluate を通し、式ファイル上の名前、行番号、元の参照先と値を照合。名前と参照の符号化を調べる core の試験で、同じ名前の列を追加する操作は行わない。改行入り・長い見出しは第277・278節。
- `cargo test --locked -j1 -p nene-ledger-core --lib short_names_round_trip -- --test-threads=1` Linux、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh short_names_round_trip` Windows で各1件、全組合せ一致。初回 Clippy の深いループの指摘で先頭2字を flat_map に変更。対象 rustfmt --check、cargo clippy --locked -j1 -p nene-ledger-core --tests --no-deps、git diff --check 成功。製品・スキーマ・抑制変更なし。

## 320. 1.3.0 の Windows 配布候補（2026-12-14・GitHub Issue #1048）

- ADR 0032/0035/0046・QLT-013・XFRM-17・SAVE-01・KEEP-02。v1.2.0 から main 5f72bf7 までの87件を対象に、Cargo.toml の版を 1.3.0 に更新。cargo metadata --offline で Cargo.lock を同期し、変更がワークスペース10パッケージの版だけであることを元のファイルと照合。README、リリースノート、Store 日英原稿、候補の記録を更新。製品コード・依存・スキーマ変更なし。抑制なし。
- `CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 make msix-check dist msix` 成功。版変換28例と引数2例、現行版 1.3.0 → 1.3.99.0、著作権表示の一致、Windows x64 release 構築と SDK の梱包成功。`cargo pkgid --locked -p nene-ledger` と変更点の版は一致。日英とも機能20件、各200字以内、短い説明200字以内、検索語7件。検査用 Python の tomllib が無くロックファイルを直接比較した。
- `sha256sum -c` で ZIP を照合。両アーカイブの CRC、展開後の exe の一致、ライセンスと第三者表示（改行を統一）、ZIP の見本4件と原本の一致、MSIX の Identity・版・x64・resources.pri を確認。最初の検査で AppxBlockMap.xml の FileHash もブロックに数えたため検査側を修正。15ファイルの Block 136個を展開後64 KiB ごとに SHA-256 と照合し、exe 全体の FileHash も一致。初回候補のハッシュは以下の通り。差し替え後は第324節を参照。

| 手元で確認した候補 | SHA-256 |
| --- | --- |
| `out/msix/NeNeLedger_1.3.99.0_x64.msix` | `7c5c4cffddd320c9a4301ae8f57dba0dee1f890c05cd55be4d34be956acfc488` |
| `dist/nene-ledger-1.3.0-windows-x86_64.zip` | `cf9c939cefc12b2e2f9ae701aacfd6c48922c1f4478cd7293f572468028f8b5a` |
| 上の両方の `nene-ledger.exe` | `669a6285435272fae1d123233ce0d4021174a0e82830f14a34ef0250c03bf931` |


- Windows 上で両方の exe の `--version` が NeNe Ledger 1.3.0。補助的に試した `--help` は標準出力なし。MSIX から展開した exe を tools/winui.ps1 で自動操作。UTF-8 の id,Price,Qty で F1 → 式で列を作る → `Total = [Pr` から Tab で補完して数量を掛け、見本と確定後の列で 360 と 200、原本不変を確認。式の書き出しを一度取り消し、再度開いた。dialog:name が入力欄を取得できず、既定名での保存は前回使用した検証用フォルダーに出た。候補のダイアログだけを対象に UI Automation でファイル名欄を特定し別の検証先も指定。両ファイルが一致し `Total = [Price]*[Qty]` を確認。保存先について変更点に追記。
- BOM 付き UTF-16LE の「品番,単価,数量」で `金額 = [単価]*[数量]` → 確定 → F1 から保存。見出し直後 CRLF、次の行末 LF、最終改行なし、品番 001/002 と計算結果 360/200 を含め期待値と全バイト一致。既存の機能試験は製品コードに変更がないため第245〜319節を再利用。git diff --check 成功。
- 施主の実機確認・IME と表示倍率、パッケージ登録下での起動、WACK、署名済み更新は未確認。管理者権限がないことと同じ Identity の公開版が登録済みであることを確認。既存版は変更していない。タグ・公開・提出は未実施。
- 最初の PR #1049 は版のピリオドを含むブランチ名で GIT-002 に失敗。ハイフン区切りのブランチで提出し直した。追加差分は本記録のみで、配布候補は同一。実機確認用の別ディレクトリに ZIP・MSIX・ハッシュ・変更点をコピーし、sha256sum -c で両方の一致を確認して ZIP を展開。

## 321. 式ファイルの列順と計算順を分ける（2026-12-14・GitHub Issue #1051）

- XFRM-17・FR-011/034・ADR 0046 補足4・QLT-008/012/013。修正前の cargo test --locked -j1 -p nene-ledger-application --lib rewritten_dependency -- --test-threads=1 で金額を直して出し直すと再読込後の列数が7のはずが4で失敗。全出力名と位置を先に集め、従来の参照先を優先して未解決なら後続列も探す。式の木から反復の深さ優先探索で計算順を一度作り、各行の値はファイルの列順で保持する。参照名を診断に添えて循環は6言語で通知。Clippy の初回指摘で初期化の行数超過と列字句の包括パターンを解消。
- `cargo test --locked -j1 -p nene-ledger-core -p nene-ledger-application --no-fail-fast -- sheet_plan:: rewritten_dependency sheet_dependencies an_unreadable_formula_file formulas_are_written_out sheet_formulas formula_import sparse_sheet_on_wide wide_formula_sheet formula:: formula_sheet:: numbered_candidates every_word_has_a_text every_language_has_the_same_holes --test-threads=1` Linux 32件、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh sheet_plan:: rewritten_dependency sheet_dependencies an_unreadable_formula_file formulas_are_written_out sheet_formulas formula_import sparse_sheet_on_wide wide_formula_sheet formula:: formula_sheet:: numbered_candidates every_word_has_a_text every_language_has_the_same_holes` Windows 32件成功。再出力で税324・税込3564・金額3240、Undo、逆順8,193本、列番号・@・文字列中の参照、循環の手前の列を誤報しないこと、自己参照と不明列で追加なしを確認。対象 rustfmt --check、両クレート cargo clippy --locked -j1 --tests --no-deps、make conformance（757ファイル）、git diff --check 成功。
- 列番号の意味は読み込み先の元の列順とファイル順に依存する。表の編集時の連動再計算はしない。スキーマ・抑制変更なし。第320節の候補には未収録。

## 322. 詳細ペインの入力位置に IME を合わせる（2026-12-14・GitHub Issue #1052）

- EDIT-11・ADR 0026・QLT-008/012/013。第320節の実機確認で起動と画面、式の入力・補助・再編集、検索置換はおおむね良好。詳細ペインで日本語を入力しても変換候補が上のセルに出るとの指摘。修正前の `cargo test --locked -j1 -p nene-ledger-application --lib -- pane_ime_follows the_pane_underlines --test-threads=1` で座標がペイン外、上のセルにも未確定の「かな」が出て2件失敗。Document::typing_area から detail_painter の描画と共通のカーソル矩形を返し、変換中の字と下線はペインだけに出す。Clippy 初回指摘で長さ・変数名・試験の複雑度を修正。
- `cargo test --locked -j1 -p nene-ledger-application -p nene-ledger -- pane_ime_follows the_pane_underlines the_composition_area f6_switches clicking_the_pane pressing_the_pane the_pane_uses_the_measured the_pane_accepts a_preedit_ ime_palette_tracks --test-threads=1` Linux 13件、`CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 bash tools/windows-tests.sh pane_ime_follows the_pane_underlines the_composition_area f6_switches clicking_the_pane pressing_the_pane the_pane_uses_the_measured the_pane_accepts a_preedit_ ime_palette_tracks` Windows 13件成功。クリック・F6・長い日本語の折り返し・改行・自動スクロール・変換中の3位置と描画の一致を確認。対象 rustfmt --check、cargo clippy --locked -j1 -p nene-ledger-application --tests --no-deps、git diff --check 成功。IME 自体の候補表示位置は新候補で実機再確認が必要。スキーマ・抑制変更なし。

## 323. 式の補完で候補の順序を保つ（2026-12-14・GitHub Issue #1056）

- XFRM-17 / FR-034 / QLT-008 / QLT-012 / QLT-013。初回候補の手動確認で⑥検索・置換と⑦保存は良好。③と⑧で、次に選ばれる候補が読みにくいとの指摘。候補を回転して先頭に選択項目を移し、見本行に選択色が付かない実装を確認。Canvas は使えず文章で設計を検討した。
- document.rs で列・関数・ひな形の候補を元の順で切り出す。command_palette.rs が全体の選択位置と表示範囲を管理し、palette_painter.rs は選択した行に既存の強調色と Tab の案内・位置を表示。6 言語の文言、ADR 0046 とリリースノートを更新。
- cargo test --locked -j1 と tools/windows-tests.sh で補完・プレビュー・見出し・履歴・文言の対象各21件成功。formula_candidates_take_priority_over_history_and_reset_after_input で2行枠の上下端と逆方向、formula_function_selection_inserts_the_call_then_offers_columns で2/3と挿入結果、viewer の formula_candidates_beyond_the_preview_can_be_inserted で枠外の8件目を確認。変更 Rust の rustfmt --check、core・application・app の cargo clippy --tests --no-deps、git diff --cached --check 成功。スキーマ変更・抑制追加なし。配布画面の実見は #1055 で確認する。

## 324. 1.3.0 の配布候補を更新（2026-12-14・GitHub Issue #1055）

- ADR 0032/0035/0046・QLT-013・XFRM-17。初回の①起動、②計算、④再利用、⑥検索・置換、⑦保存はおおむね良好。④の依存順と⑤の詳細ペイン IME を反映した 1184ea4 の中間版（ZIP 825eb16e3ec509b361a8882861ff9aaa3928f895cd26a3d706ecf10e2ca9c6ad、MSIX 520528a2f6f27bff6488f207fc80ecc7c4b94320bdc32106a2d20f9bf783497d）は15ファイル・136ブロックの照合後に退避。③⑧の補完も含む b40b368 に差し替え。Tab 連続入力後の Enter で開始列に戻す提案は現行の下移動を変えるため今回保留。
- CARGO_BUILD_JOBS=1 ionice -c3 nice -n 15 make dist msix で構築。作業ブランチと統合後のツリーは git diff --exit-code で同一。2度のリンクで exe の PE 時刻とチェックサムに差（cmp -l の137、138、217バイト目）。ZIP を退避し、同じビルド出力から make dist で再梱包。第320節のロックファイル・掲載文・アーカイブ検査を再適用し成功。15ファイル・136ブロック、exe 全バイト一致。Windows 側で sha256sum -c と両方の --version（1.3.0）を確認。[今回の SHA-256](../store/README.md)。
- MSIX から展開した exe と専用の CSV で Windows 実行。F1 で式作成、[ から ↓ で商品コード・商品名・単価・数量の2行目を強調し「Tab で挿入 · 2 / 4」。Tab で [商品名] と果物の見本を確認。式を読み込むダイアログの入力欄は保存時の ID では取得できず、検証プロセスの UI Automation で特定。閉じたダイアログの撮影に失敗し、親画面を再取得。循環は2行目の金額を示し列を追加せず。続けて逆順の式を読み、税込金額・消費税・金額の順に 396/36/360、1100/100/1000、330/30/300、単価なしと abc は空。cmp で CSV と式2件の原本不変を確認。
- 変更は記録のみ。第321〜323節の試験を再利用。スキーマ変更・抑制追加なし。2026-12-14 に施主が更新候補で詳細ペインの日本語 IME と式の補完候補の操作感を再確認し、両方とも良好と報告（#1059）。開発登録、WACK、タグ、公開、提出は未実施。

## 325. GitHub 正式版 v1.3.0（2026-12-15・GitHub Issue #1061）

- ADR 0032・0035 / QLT-013。第324節の実機確認後、cargo pkgid --locked と git diff で版・候補からの製品と配布手順の不変性を確認。main d692b9e にタグを付けて送信。[Release](https://github.com/hideyukiMORI/nene-ledger/actions/runs/49316431945) 成功。checkout の Node.js 20 廃止に伴う 24 での実行の警告あり。gh release view で最新版、下書き・先行版ともに false。公開時刻 00:04:23 JST。
- gh release download で取得し sha256sum -c、GitHub の digest、unzip -t で照合。ZIP は 2,611,428 バイト、SHA-256 は 566f489ea152b7f9e54c1c5d542065b0f495fabb6f5fe56745ca1a7011342d40。exe は ef5134a510fadde02a6c3d55ecb203eff7e2b21f4af01fd2969fd1d417cbc311。diff -qr で exe 以外が手元の候補と一致。Windows へコピー後もハッシュ一致、公開 exe の --version は NeNe Ledger 1.3.0。
- Store は別工程。MSIX は第324節と同一。WACK 本体と開発者モードを確認。未昇格で同じ Identity の Store 版 1.2.99.0 が登録済み。仮想環境一覧の取得は権限不足。既存版の扱いを確認するまで登録変更を保留。公開時点で WACK 結果なし。文書のみ更新。スキーマ変更・抑制追加なし。

## 326. Store 提出候補 1.3.99.0 の WACK（2026-12-15・GitHub Issue #1063）

- ADR 0035 / QLT-013。第325節の保留後に既存版の扱いを確認。Get-AppxPackage と winget list で Store 版 1.2.99.0 を確認。設定を退避し、Get-FileHash で一致を確認。対象プロセスの不在とスクリプト・MSIX のハッシュを確認し、管理者 PowerShell で tools/wack.ps1 -Package に第324節の MSIX を指定。appcert reset と test を実行。終了コード 0。検査後の MSIX は同じ SHA-256。登録は引き続き Store 版 1.2.99.0。削除・再インストール不要。diff -qr で設定に差なし。
- XML の総合判定は子要素から取得できず、REPORT の OVERALL_RESULT 属性で WARNING を確認。TEST の RESULT を集計し 24 件中 PASS 22、必須 DPIAwarenessValidation が WARNING、任意のブロック済みの実行可能ファイルが FAIL（CreateProcessW と cmd.exe への参照）。XML の SHA-256 は a8b636ec071321ea059119437d6beceb8d154b6dd8c4b004fa94a52cd8622b26。XML とログはローカル保管。判定の詳細は [Store の記録](../store/README.md) を参照。WACK 合格を条件とする規則は planned のまま。
- 記録だけの変更。製品の試験は第321〜324節を再利用。スキーマ変更・抑制追加なし。Store への提出・認定・署名された更新の確認は未実施。

## 327. Microsoft Store への 1.3.0 提出（2026-12-15・GitHub Issue #1065）

- ADR 0035 / QLT-013。施主の提出指示を受けた。以前のブラウザーへの接続は HTTP 404。提出専用のブラウザーで施主がサインインし、製品 ID 9NWL80964HVB と公開中の Submission 3 を確認して更新を開始。画面の文字だけでは開けなかった項目はリンク先とアクセシビリティ上の名前で特定した。
- sha256sum とアップロード直前の SHA-256 が第326節の MSIX と一致（32bab1215960b928120eb13a73b656efd8e577778f2af4d5698b3813ab833135）。Windows デスクトップで優先順位1、旧版は同じ対象の上位版があるため保存時に外れる旨を確認。保存後 Validated。runFullTrust の理由と、追加テスト情報に DPI とプロセス起動関連の説明が残っていることを確認。
- v1.2.0 と v1.3.0 の日英掲載原稿を抽出。既存値を照合し、各3項目の差分だけを反映。保存後に開き直し、説明・新機能・短い説明・機能20件の各23項目が一致。画像は各5枚の表示を確認。画像の再アップロード・バイト照合はしていない。認定通過後すぐに公開する選択を確認。
- 00:29:37 JST に Submit for certification を実行し、Submission 4 の In certification を確認。公開版はまだ Submission 3。認定・公開・署名済み更新は未確認。文書のみ変更し、製品試験は第321〜326節を再利用。スキーマ変更・抑制追加なし。

## 328. 1.3.0 の Store 公開確認（2026-12-15・GitHub Issue #1068）

- ADR 0035 / QLT-013。Store の製品ページはブラウザー外の取得に失敗、winget show は版が Unknown。curl で https://displaycatalog.mp.microsoft.com/v7.0/products/9NWL80964HVB の market と languages に JP・ja-jp、US・en-us を指定。01:15 JST に双方の DisplaySkuAvailabilities の PackageFullName が HideyukiMori.NeNeLedger_1.3.99.0_x64__3sft4ch5kzywy であることを確認。LastModifiedDate は 00:48:02 JST。認定や公開の時刻とみなさない。
- 説明の取得項目を Description から実際の ProductDescription に修正。Python で両言語の説明と制限を見出し込みでつなぎ、空白を正規化して一致。ShortDescription も各原稿と完全一致。Get-AppxPackage では確認端末はまだ Store 署名の 1.2.99.0。インストール・更新・起動は行っていない。文書のみ変更。スキーマ変更・抑制追加なし。

## 329. 未保存の編集を選択範囲の集計に重ねる（2026-12-15・GitHub Issue #1082）

- #1071 の調査で、窓内・再読・裏の集計がいずれも原本の値を読んでいた。修正前に `cargo test -p nene-ledger-application edited_totals` で 1 を -2 に直して 2 と選ぶと合計が 3 のままになることを再現した。
- ARC-001・RS-004・ADR 0024。CellEdits::resolved で行と列の同一性から値を引き、明示した欠落を空文字と区別する。再読時は窓と列順を揃える。集計の再利用に履歴の更新番号を含め、裏の処理には開始時の差分を渡す。原本の幅の警告は従来どおり。
- `cargo test --locked -p nene-ledger-application -p nene-ledger totals` は app 5 件と application 11 件が成功。裏の試験は当初 -1.5 と 1.5 の合計に 0 を期待し、実際は小数桁を保つ 0.0 だったため期待値を訂正。見出し、短い行への追記、欠落と空欄、切り詰めも対象。
- 履歴番号の追加後に `cargo test --locked -p nene-ledger-application -- totals a_range_outside_the_visible_rows a_range_over_the_row_limit a_cell_chosen_twice vim_value` が 14 件成功。同一範囲の再選択、再読、Undo、重複、10 万行境界と中止を確認。裏の畳み込み自体は変更がなく 5 件を再利用（QLT-001・012）。
- 変更した Rust ファイルの rustfmt --check は条件式の改行を整えて成功。git diff --check と `cargo clippy --locked -p nene-ledger-application -p nene-ledger -p nene-ledger-core --all-targets --no-deps` も成功。スキーマ変更と抑制追加なし。大量編集時の差分複製コストは未測定。並べ替え・絞り込み中の大範囲の制約と列合計の操作は #1071 に残る。

## 330. 表示順を変えた後の大範囲の集計（2026-12-15・GitHub Issue #1084）

- #1071・ARC-001・ADR 0040。見出しを含まない QueryResults から、単一矩形に含まれる行を原本位置で取り出す。最小から最大までを裏で読み、属する行だけを TotalsFold に入れる。列と編集値は §329 と同じ経路。切り詰め判定より先に範囲外を除く。行列の構成変更後と、表示を切り替えた複数範囲の大規模集計は従来どおり拒む。
- 初案の昇順配列で `cargo test --locked -p nene-ledger -p nene-ledger-application -- projected_totals a_range_over_the_row_limit` 3 件成功。選択 100,001 行で逆順・途中の欠落・両端の選択外を照合。ragged.csv の原本 1, 3 行目だけを足し 5 を確認（0 始まり）。
- 準備時間の比較（QLT-014）。一時 Rust プログラムを rustc -O --edition 2024 で構築。0 からの偶数の u64 列を、seed=1084、各 i=1..n で seed を 6364136223846793005 倍して 1 を足し（64 bit 折り返し）、i と (seed >> 12) % (i+1) を交換。各 3 回。入力は black_box を通し Instant で計測。初案の比較用に複製・最小最大・sort_unstable を続けた合計（初案そのものはソート後の両端を参照）と、ProjectedRows::new の実装を同じ入力で測った。CSV の読み取り・集計や画面全体の時間は含まない。

| 行数 | 複製＋最小最大＋整列 (ms) | 行集合作成 (ms) |
|---:|---|---|
| 100,001 | 2.65 / 2.24 / 1.59 | 0.33 / 0.31 / 0.31 |
| 1,000,000 | 23.13 / 30.00 / 28.37 | 3.86 / 5.32 / 5.66 |
| 4,000,000 | 137.68 / 140.85 / 113.19 | 22.94 / 26.37 / 38.08 |

- 64 行ごとに 1 語のビット集合を選び、行番号の列より大きくなる疎な場合だけ昇順配列にした。疎な場合の時間は未測定。準備は画面側に残る。走査の進捗は原本の区間が分母。
- `cargo test --locked -p nene-ledger -p nene-ledger-application -- totals a_range_over_the_row_limit` 成功（application 14 件、app の集計試験を含む）。語の境界・空集合・疎な番号と u64 上端を追加。`cargo clippy --locked -p nene-ledger-application -p nene-ledger --all-targets --no-deps`、変更ファイルの rustfmt --check、git diff --check 成功。保存形式・抑制の変更なし。

## 331. 単一列の合計を区別して表示する（2026-12-15・GitHub Issue #1086）

- #1071・FR-012・VIEW-14。見出しまたは Ctrl+Space の既存の列選択を使う。単一列だけ、列名（長ければ省略）・全行か表示行か・数値件数を示す。数値が無ければ「数値なし」。索引未完了の推定値は全行の結果にしない。列数違いの警告は先頭に残す。保存形式変更・抑制追加なし。
- `cargo test --locked -p nene-ledger-application -p nene-ledger-core -- totals the_header_selects wording::tests` で application 15 件と core 8 件成功。列「金額」の 360、1000、300、空欄、abc で全行 1,660・表示行 660、数値なしと合計 0 を区別。6 言語の語の網羅と引数を照合。
- `cargo clippy --locked -p nene-ledger-application -p nene-ledger-core --all-targets --no-deps` の関数長と試験変数の再定義を、表示関数の分離と改名で解消。application 15 件を再実行、core は文言不変で再利用。対象 rustfmt --check と git diff --check 成功。狭い窓や Windows 実機での視認性は未確認。

## 332. 表示を保ったまま全行の合計に切り替える（2026-12-15・GitHub Issue #1088）

- #1071。並べ替え・絞り込み中に単一列全体を選んで Ctrl+Space を再度押す。対象だけを全行に替え、再度押すと表示行に戻す。全行は原本の見出し位置を除き裏で集計し、通常の選択やコピーには表示行を使う。索引の完了前や行列構成の変更後は全行集計を拒む。
- 試験は最初に未対応の「<」を指定し操作欄が閉じなかったため、既存の「<= 360」に訂正。試験関数を切り出した際に残ったクロージャの開始行を除去。Clippy の初期化関数の長さ超過を、再利用条件と対象切替を TotalsCache に集約して解消。
- `cargo test --locked -p nene-ledger -p nene-ledger-application -- totals the_header_selects keys_select_whole` が app 8 件・application 16 件成功。3 行の合計 660 → 1,660 → 660、全行集計時のコピー 360・300、未保存状態と原本の不変を確認。100,002 行の CSV で 1 を 2 に変更し、表示行の裏処理を全行に切り替え、101,002 → 100,002 を描画命令で照合。元ファイルは同一。
- `cargo clippy --locked -p nene-ledger -p nene-ledger-application --all-targets --no-deps`、対象 rustfmt --check と git diff --check 成功。スキーマ変更・抑制追加なし。Windows 実機未確認。
- 追加確認で Esc が集計中止より先に絞り込みを解除していた。計算中の 1 回目は集計だけを止め、遅い完了通知を拒否し、次の Esc で表示を戻すよう修正。`cargo test --locked -p nene-ledger-application -- projected_totals a_range_over_the_row_limit` 3 件と application の対象 clippy が成功。集計完了・コピー経路は不変で上の結果を再利用。

## 333. 手動で隠す行を区間で管理する（2026-12-15・GitHub Issue #1090）

- #1070・VIEW-03。手動で隠す行を保存順の半開区間で持つ。隣接・重複を統合し、見出しと再表示部分を除く。各区間の累計件数を使い、隠す前後の位置を二分探索で対応させる。1 始まりの :hide と :show の範囲、選択を使う :hide、:show all の解釈まで。画面への接続と保存確認は後続。
- `cargo test --locked -p nene-ledger-application -- hidden_rows row_visibility` 5 件成功。2〜4 行と 8 行の個別解除、複数見出し、u64 境界、8 行の小表で 44 × 44 通りを単純な行別判定と照合。不正な範囲は拒否。
- Clippy の引数型、入れ子、複雑度の指摘を受け、型引数を明記。試験の列挙を反復子に変えても深かったため照合を別関数へ分離。再試験と `cargo clippy --locked -p nene-ledger-application --all-targets --no-deps --message-format=short`、対象 rustfmt --check、git diff --check 成功。スキーマ変更・抑制追加なし。

## 334. 行の非表示を操作欄と表示順に接続（2026-12-15・GitHub Issue #1092）

- #1070。手動の非表示は保存位置に持つ。並べ替え・絞り込みがあるときは結果上の除外位置を作り、無ければ区間だけで行番号と表示位置を対応させる。:hide は選択、:hide 2-4 と :show 2-4 は保存位置、:show all は手動の非表示だけを戻す。索引完了が前提。絞り込み解除で隠した行は戻らない。構造編集は従来の表示中の制約を共有し、構造の Undo では表示を解除する。
- `cargo test --locked -p nene-ledger-application -p nene-ledger -- row_visibility row_query projected_totals column_totals projected_added_rows` が app 10 件・application 11 件成功。2〜4 行と 8 行の個別解除、全行からの復帰、逆順から 1000 を隠し、合計 660 → 1660、コピー、非表示中の 9 への編集値を元の順で保存したバイト列を照合。既存の表示順検索も対象。
- `cargo test --locked -p nene-ledger-application row_visibility` 3 件成功。追加した 2 件で挿入・削除の Undo と 10 万行超の背景集計に渡す区間を確認。製品コードは不変で他の結果は再利用。
- 初回 Clippy の入れ子・冗長なクロージャ・関数長・変数名の指摘を選択と画面反映の分離などで解消。`cargo clippy --locked -p nene-ledger-application -p nene-ledger --all-targets --no-deps --message-format=short` と追加試験後の application の同検査、対象 rustfmt --check と git diff --check 成功。スキーマ変更・抑制追加なし。行番号脇の再表示操作と実機の視認性は未確認。

## 335. 行番号欄から再表示（2026-12-15・GitHub Issue #1094）

- #1070。非表示中だけ TableLayout の行番号欄に幅を加える。QueryResults::reveal で本文の +件数と左上の ↶総件数の対象を決め、クリックも操作欄と同じ処理に渡す。両側に隠した範囲があれば直前を優先する。表示順が元のままなら末尾を除いて次の行だけにボタンを置く。
- `cargo build --locked -p nene-ledger`、`cargo test --locked -p nene-ledger-application -p nene-ledger-core -p nene-ledger -- row_visibility table_layout::tests the_header_selects` は app 2、application 5、core 10 件成功。Clippy の変数名と同一の分岐を整理し、row_visibility_gutter を再実行。対象 clippy（application・core、--all-targets --no-deps）と rustfmt --check、git diff --check 成功。
- Xvfb 1024×640 の X11 版で検証。初回はソケット接続できず、既存の screenshot と同じ localhost 表示に変更。ウィンドウ名検索で入力先が空のため xwininfo で ID を取得し xdotool でフォーカス。見出しと本文 5 行の CSV を開き、F1 → :hide 3 で上下の +1 重複を見つけて修正。再度 3 行目を隠し (58,111) で個別に戻し、:hide 1-6 から見出しの (58,50) で全件復帰。import した両方の復帰後 PNG は md5sum が一致。空表示時の詳細案内は #1095。Windows 実機は未確認。スキーマ変更・抑制追加なし。

## 336. 表示対象が無い場合の詳細欄（2026-12-15・GitHub Issue #1095）

- §335 の画面確認で見つけた誤案内。元の本文が空のときの案内は維持し、手動非表示か絞り込みで空なら表示対象が無いと伝える。6 言語を変更。
- `cargo test --locked -p nene-ledger-application -p nene-ledger-core -- detail_distinguishes a_header_only_table wording::tests`、同 2 クレートの clippy --all-targets --no-deps、変更ファイルの rustfmt --check と git diff --check が成功。新しい描画試験で手動非表示と絞り込みを確認。
- `cargo build --locked -p nene-ledger` 後、§335 の Xvfb 操作を再現。英語の詳細欄で No rows are visible を確認。個別復帰と全件復帰の画像は cmp で一致。Windows 実機は未確認。スキーマ変更・抑制追加なし。

## 337. Tab で始めた行入力（2026-12-15・GitHub Issue #1072）

- EDIT-01・ADR 0026。Basic の単一セルで Tab が右へ動いたときに起点を覚え、通常の Enter で値を確定後、表示順の次行の開始列へ戻る。最終行ならその場。Shift+Tab 単独では開始せず、起点まで戻ると解除。クリック・矢印・Esc・表示変更でも解除する。枠のアニメーション設定とは独立。README の既出荷版の節に紛れていた列合計と、非表示コマンドも未出荷の節へ移した。
- 試験用の行配列は型が合わずスライス指定に修正。Clippy の入れ子の指摘は早期 return で解消。`cargo test --locked -p nene-ledger-application -- tab_entry typing_on_a_cell tab_goes_on escape_cancels_without ctrl_enter preedit` 18 件成功。X11 は `-p nene-ledger-ui-x11` の every_key_in_the_list と preedit の 4 件成功。追加の f2_continues、the_composition_area、undo_and_redo_move、removing_rows_keeps の 5 件中 2 件が旧移動先を期待。IME の矩形試験では右矢印で従来の列へ進み、Undo の試験では Enter の移動先だけを更新。修正 2 件は再実行して成功。
- `cargo test --locked --target x86_64-pc-windows-gnu -p nene-ledger-application -p nene-ledger-ui-win32 -- tab_entry every_key_in_the_list keys_map_to_the_same_intents control_enter_fills` でテスト exe 各 3 件成功。上の修正 2 件も Windows の application テスト exe で成功。実際の IME 変換と Windows ウィンドウは未確認。
- `cargo build --locked -p nene-ledger` 後 Xvfb 1024×640 で xdotool の Right 1 2 Tab 3 4 Tab 5 6 Return を入力し、B2〜D2 の 12・34・56 と B3 の選択を画像で確認。application の clippy --all-targets --no-deps、対象 rustfmt --check と git diff --check 成功。スキーマ変更・抑制追加なし。

## 338. 選択数と指定数で空行・空列を足す（GitHub #1067・EDIT-03 / FR-005 / ADR 0027）

- Ctrl+Shift+Insert で既存の下挿入。Enter 系や Vim の文字キーを変更しない。編集時は既存の挿入意図と同じ確定経路。F1 は :above / :below 1〜100000、:left / :right 1〜16384。貼り付けの上限を共用。個数不正は例を出して入力を残す。履歴は各方向1件。
- 表端の＋ドラッグは今回は見送り。フィル操作の連番・複製と空欄の追加を見分けにくく、見出し移動の隣で意図せず保存対象を増やす危険もある。再検討時は追加数予告・離して確定・Esc 取消を含む試作で区別できるか評価する。利用者試験は未実施。
- cargo test --locked（対象パッケージ限定）。アプリ counted_insert 2件で見出し付きCSVに下100行・右5列、Undo / Redo、保存結果と再読込後の列数、上2行・左2列、読み取り専用・ソート・フィルター中の拒否。初回は失敗時にもパレットが閉じると仮定した試験補助を使用、0件だけ直接入力して開いたままになることを確認。application の counted_insert_bounds / rows_are_inserted_above / a_read_only_table_refuses、X11 の counted_insert_shortcut / control_jumps_to_the_ends / vim_toggle_and_page、キー表示追加後 command_id::tests / key_guide::tests 6件成功。
- 同 --target x86_64-pc-windows-gnu で application の counted_insert / rows_are_inserted_above と Win32 の control_keys_zoom / control_enter_fills / vim_toggle_and_page 成功。Windows 実画面と実際のIME変換中は未確認。cargo build --locked -p nene-ledger 後、Xvfb で4列CSVの1件目から Ctrl+Shift+Insert、F1 :right 2、Enter、Ctrl+S。保存した6列CSVの1件目と2件目の間に区切り5つだけの空行を確認。
- 初回の clippy 指摘（フィールド可視性、must_use、プレビューと試験の複雑度）をアクセサ・関数分割等で解消。app / application / ui-x11 の cargo clippy --locked --all-targets --no-deps、変更Rustの rustfmt --edition 2024 --check --config skip_children=true、git diff --check 成功。

## 339. F11 と操作一覧からの全画面切り替え（GitHub #1079・WIN-10 / FR-025 / ADR 0013）

- 6言語の操作名と F11 を同じ RootCommand で受けて、Session の要求を窓ごとに一度だけ処理。Win32 は同期の WM_SIZE を受け取るため状態の借用を解いてから配置を変える。復帰用の WINDOWPLACEMENT はメモリだけに残す。RS-010 の unsafe_code 抑制は Fullscreen::enter / leave の2か所（ADR 0002 の4、理由と SAFETY を併記）。
- cargo build --locked --target x86_64-pc-windows-gnu -p nene-ledger で作った exe に専用のCSVを開き、自窓へ WM_KEYDOWN の F11 を2回送って GetWindowRect / IsZoomed / GetDpiForWindow を比較。左にある150%の画面と125%の画面の各々で通常・最大化の計4条件。切替後の矩形は対象画面全体と一致、復帰後の座標・寸法・最大化状態・倍率はすべて切替前と一致。画面取り外しと解像度変更は未確認。
- cargo build --locked -p nene-ledger。Xvfb 1440×900 と一時展開した JWM で通常（28,28 で800×550）・タイトルのダブルクリックによる最大化から F11。両方とも 0,0 で1440×900、xprop で _NET_WM_STATE_FULLSCREEN を確認。F1 で fullscreen を検索し Enter、xdotool getwindowgeometry と xprop の前後の差分なし。EWMH 対応が必要。
- cargo test --locked の対象。viewer の fullscreen_preserves_pending_edit_and_selection_from_key_and_palette、application の command_id::tests / key_guide::tests / the_key_list_runs / no_key_ever、X11 の fullscreen_from_f11 計10件、同 Windows ターゲットの Win32 の fullscreen_from_f11 / insert_below_requires / control_keys_zoom 3件成功。core の command_word フィルターは該当0件、操作語の対応は command_id で検証。
- 初回の clippy で CommandId の6関数が61行、Win32 の数値型と前節のキー試験の複雑度も指摘。倍率別の語を集約し、ヘルパー抽出、型明示、試験分割で解消。対象の cargo clippy --locked --all-targets --no-deps（Linux は core / application / ui-x11 / app、Windows は ui-win32 / app）、変更Rustの rustfmt --edition 2024 --check --config skip_children=true と git diff --check 成功。

## 340. 手動非表示だけの検索位置を区間で引く（GitHub #1101・#1070 / FIND-01 / VIEW-03）

- 行が原本順のまま、並べ替え・絞り込みがないときに限って、検索開始時の非表示区間と見出し・対象範囲を保持。画面と同じ QueryResults::visible_line で引く。構造変更や行クエリ時は従来の行IDの位置表。
- cargo test --locked -p nene-ledger-application -p nene-ledger -- row_visibility hidden_find projected_lookup projected_added_rows_find projected_problem_pass row_query_search row_query_problem で9＋5件成功。前書きと2段見出しを含む小表の全区間を表示列挙と照合。全件非表示と部分復帰、検索開始後の復帰、実ジョブの前後検索・折り返し・再表示、問題箇所への移動も確認。
- 対象2パッケージの cargo clippy --locked --all-targets --no-deps で照合試験の入れ子が深く、関数分割だけでは足りず範囲の列挙も平坦化。再検査と変更した hidden_find_matches、変更Rustの rustfmt --edition 2024 --check --config skip_children=true、git diff --check 成功。準備時間と最大RSSの比較は benchmarks 第76節。

## 341. 値の選択を文字列集合で照合する（GitHub #1103・#1073 / FILT-01 / ADR 0040）

- 既存の text in の復号結果を列条件に渡し、選択項目ごとの Equal の OR を置換。空文字・0・00・a・A・末尾空白つきの a の64部分集合×欠落と未登録値を含む8入力について従来結果と比較。別の列との AND でも空欄・欠落・001・1 を確認。
- cargo test --locked -p nene-ledger-application -p nene-ledger-core -- row_query column_values filter_condition::tests filter::tests column_menu は15＋11件成功。初回 clippy の試験内の入れ子をフィルターで削減し、残った未使用変数も修正。row_query_value_set_matches_the_previous 再実行、同2パッケージの cargo clippy --locked --all-targets --no-deps、変更Rustの rustfmt --edition 2024 --check --config skip_children=true、git diff --check 成功。部分計測は benchmarks 第77節。

## 342. 候補の右端に全行での出現回数を表示（GitHub #1073・FILT-01 / STAT-02 の件数）

- 値を探しても件数は変えず、全選択の右で全行が対象と明示（6言語）。手動非表示・他列の絞り込みを含む未保存の表を使い、見出しは除外。欠落は候補に入れず空文字だけを空欄にする。原文を ValueCounts で数え、文字列順を維持。256種類から ADR 0041 の1万種類まで拡張。1値4096バイトと従来の文字列総量の最大1 MiBを保ち、上限超過時は候補を破棄して走査を打ち切り条件入力へ。割合やヒストグラムは対象外。
- cargo test --locked -p nene-ledger-application -p nene-ledger -- column_menu column_values value_picker は11＋2件、同 --target x86_64-pc-windows-gnu も11＋2件成功。column_menu_counts_raw_values_across_filters_and_restores_checks で復元と検索後の選択、value_picker の実ジョブで他列と非表示と編集値・取消・超過を照合。初回の row_query を含む22件も成功。上限ちょうどの重複、9999候補の往復も確認。
- cargo build --locked -p nene-ledger、Xvfb で見出しの矢印から Enter。空欄1、001 と 1 は各2。Enter・↓・↓・Enter・Home・Enter で 001 の2行だけ残った。チェック記号が潰れていたので枠と塗りに変更し、1項目だけ選択した画像で判別を確認。12万種類は初回に行番号の幅が違いボタンを外したため座標修正。条件入力への案内と、再度走査直後に Esc を押して元の表に戻ることを確認。Windowsの同画面は未確認。
- 試験の複雑度・数値型・文字列への追記を直して対象2パッケージの cargo clippy --locked --all-targets --no-deps が成功。追記を直した value_picker_cancel を再実行。変更Rustの rustfmt --edition 2024 --check --config skip_children=true、git diff --check 成功。

## 343. 表示順の書き出しと検査を同じ順にする（GitHub #1106・#1074 / ADR 0036・0040）

- QueryResults の位置配列を Arc で共有し、Document の画面用と ExportView の出力用で同じ original_line を使う。表示順のうち保存順で連続する部分を塊の上限までまとめる。構造変更がある場合も行IDを保つ。出力の区切りは出力位置、問題セルは保存順の位置で知らせる。行が不足したら中断。通常保存には指定しない。
- cargo test --locked -p nene-ledger-application -- export_planning::tests row_visibility row_query hidden_find が33件成功。初回の試験で no_std の vec! に alloc の指定を補った。projected_export 2件で前書き・固定2段見出し・引用符内改行・非表示と編集済みの文字検査・取消・本文0件・見出しなし0件・追加行・既定出力を確認。application と app の cargo clippy --locked --all-targets --no-deps、変更Rustの rustfmt --edition 2024 --check --config skip_children=true、git diff --check 成功。画面と実ファイルへの接続は後続。

## 344. 表示対象の書き出しと出力先（GitHub #1074）

- `cargo test --locked -p nene-ledger-application -p nene-ledger -- visible_export export_stage export_command export_target exporting::tests encoding_inspection_` と追加の visible_export 2 件、Windows GNU ターゲット実行（projected_export も含む、24+6件）成功。非表示の変換不能文字を除いた Shift_JIS、再検査の元位置、同順位、未保存編集、見出しのみ、同一先拒否、10万行の取消、通常保存を確認。行の境界は §343。
- X11 仮想画面で `:filter 1 text = 001` → F1 Export → Right → End → Enter → Enter。既定名に見出しと 001,A / 001,B の2件のみ。初回の別名指定は Ctrl+A が効かずパスが連結され失敗。出力先で全選択を扱い、切れていた範囲を説明の先頭に移動。再試行で 2 / 5 と表示順を読み取れ、Ctrl+A → 別名入力で同じ内容を確認。末尾の形式は幅により省略。
- application の visible_export_target、export_target_stage、previous_query_is_selected 計3件、Windows でも visible_export_target 成功。上書き許可を新しい名前に引き継がない。対象3パッケージの clippy --all-targets --no-deps、rustfmt、git diff --check 成功。抑制追加なし。

## 345. 列の要約の集計（GitHub #1109）

- `cargo test --locked -p nene-ledger-application -- column_summary column_values` 8件成功。001 と 1、空文字と欠落、2種類5行の重複、Unicode スカラー数、種類上限超過後の長さと件数を検証。種類・重複は空欄と欠落を除外し、頻度が確定できないときは None。従来の一覧は上限で中断。
- core / application / app の clippy --all-targets --no-deps、rustfmt と git diff --check 成功。抑制追加なし。合成400万行の時刻と最大常駐量、状態破棄は benchmarks §78。

## 346. 列要約から重複行・空欄へ（GitHub #1075）

- `cargo test --locked -p nene-ledger -p nene-ledger-application -- column_summary value_picker column_menu row_query_header column_values` Linux と Windows GNU 実行で各18件。拡張した表示行数の調整後は Linux で column_summary、column_menu、the_panel_sits、row_query_header、column_values 計18件。通常パレット、低い窓、非表示・編集・取消、重複2行・空欄1行・欠落1行、解除と原本不変。対象 clippy、rustfmt、git diff --check 成功、抑制追加なし。
- X11 で 001,001,1,空欄,2 の列を見出し → End → Enter。5件、3種類、重複1種類2行、空欄1、欠落0、長さ1〜3。Down → Enter で 001 の2行のみ。初回はメニュー上限10件で列要約がスクロール先に隠れた。高さに収まる操作はまとめて見せ、1024×640で最初から読めてクリックで開けることを再確認。100万行の上限・中止は benchmarks §79。

## 347. 列の合計の中止・再開と切替（GitHub #1071）

- 100,002行の列で Esc → 再び Ctrl+Space が中止のままになることを column_totals_cancel_restart_and_switch_columns_before_delivery で再現。中止済みの列を明示的に選び直すときに再利用を解除。再開直後に隣の列へ移り、2.5 × 100,001 − 0.25 = 250,002.25 と列名、全行の表示、原本不変を確認。column_totals_retry_on_header_or_shortcut_but_never_on_redraw で再描画、見出し再選択、絞り込み中の全行の再開を区別。
- `cargo test --locked -p nene-ledger -p nene-ledger-application -- column_totals projected_totals the_header_selects_a_whole a_range_over_the_row_limit row_visibility_survives_filter` を Linux と Windows GNU で実行、各11件成功。対象 clippy、rustfmt、git diff --check 成功。抑制追加なし。編集・範囲・見出し・空欄・数値なしと0の区別は §329–332、通常の件数・平均は §31–32。

## 348. 並べ替え後の再表示と末尾の2区間（GitHub #1070）

- 旧実装は保存順で隣を探すので、表示上連続した非表示が別の位置に出て、残り1行の上下では直前しか選べなかった。表示順の除外区間から件数と範囲を取り、押したときだけ保存順で該当行をまとめて戻す。row_visibility_sorted_gaps_restore_only_the_displayed_neighbours で上2件・下1件を各々クリックし、別に隠したフィルター対象外の行が隠れたままなのも確認。
- `cargo test --locked -p nene-ledger -p nene-ledger-application -- row_visibility hidden_rows hidden_find projected_totals` Linux と Windows GNU 実行で各19件成功。構造変更の取消・見出し保護・検索・集計・保存も含む。対象 clippy、rustfmt、git diff --check 成功。抑制追加なし。
- X11 仮想画面で D,B,C,A を文字昇順に並べ、:hide 2-3 と :hide 5 で C の横に ↑2 と ↓1、見出しに ↶3。↓1 をクリックし C,D の2件と +2、↶2 を確認。

## 349. 計算列の利用条件を先に確認する（GitHub #1114）

- 直接入力は既に開始前に制限があった。従来の式ファイル読み込みはファイル読取後に判定しており、投影時には理由がなかった。選択前にも条件を調べ、編集確定は適用時まで待つ。索引・行数・表示条件を6言語で通知。X11 の100万データ行で F1 の直接入力と式ファイル読込の両方が見出し込み1,000,001行、上限100,000行と表示。
- `cargo test --locked -p nene-ledger-application -p nene-ledger -- formula_preflight formula_sheet formula_history formula_preview rewritten_dependency duplicating_a_column duplicating_rows_` Linux・Windows GNU で各13件成功。選択前の未確定編集、境界、原本不変、依存順、Undo を含む。対象 clippy・rustfmt・git diff --check 成功。抑制追加なし。変更前の計測は benchmarks §80。

## 350. 計算列の入力列の限定（GitHub #1077）

- `cargo test --locked -p nene-ledger-application -p nene-ledger -- formula_sources formula_sheet formula_history formula_preview rewritten_dependency sheet_dependencies sparse_sheet rewrites_of_a_formula wide_formula_` Linux と Windows GNU で各11件成功。初回の試験で事前の編集が次行へカーソルを動かしていたので、編集前の表から始めた。原本の1列目の未保存変更と10列目を掛ける。列の足りない行、途中の001、Undo と Redo 後の保存、書き直しでの列番号と式ファイル内の依存を確認。
- 対象 clippy、rustfmt、git diff --check 成功。抑制追加なし。計測と全行照合は benchmarks §81。上限を変えない判断と分割・規則保持の比較は §80。

## 351. 公開版と機能表の照合（GitHub #1078）

- v1.3.0（d692b9e）と開発版（01e668c）を比較。git show で ColumnValues の値集合と §219 を照合。件数は開発版 §342 で追加。同じ列の候補選択と RowQuery::parse の条件結合は別で、一般の OR・NOT・正規表現の指定は未接続。式で作った列の書き直しは §240、元の任意列の上書きは含まない。VIEW-14 は §31・32 の範囲と §329〜332・347 の単一列を区別。
- `git diff --exit-code v1.3.0 -- crates/app/src/preferences.rs crates/core/src/language{,_choice}.rs crates/adapters-{windows,x11}/src/display_language.rs` 差分なし。§197・199 の観測と起動時の画面への接続、§200 の設定保存を照合。開発版を Xvfb 1024×640、空の XDG_CONFIG_HOME、LC_ALL を ja_JP / en_US / zh_CN / zh_TW / ko_KR / es_ES / xxx（各 .UTF-8）で起動。同じ5行の表の状態欄を撮影し順に日本語・英語・簡体字・繁体字・韓国語・スペイン語・英語を確認。Windows は §197 の地域名実測。今回 Windows の画面切替は未実施。
- LANG-01・03・04 は全体未確認。列メニューなどに core の表以外の文言が残り、ADR 0011 の既に計算した内訳の言語も要確認。X11 frame_surface の FONT_FAMILY は Noto Sans CJK JP、Win32 pen の LOCALE は ja-jp 固定。
- Python で番号・フェーズ・状態・FR の並びから225行と一意な225番号を抽出。セル内の縦棒を列と誤認しない。取り下げ2件を除くと124・72・26・やらない1。初回はロードマップの区切りの空白の有無で一部を数え漏らしたため、斜線の前後の空白を許して M5a〜e 全番号とフェーズ2の全番号の整列結果が一致することを確認。git diff --check 成功。xtask・tools・.github の状態語依存を git grep で調べ、集計処理は見つからなかった。既存5区分と根拠欄で実装の範囲を記す。段階を追加すると規範と既存行の再分類が必要になり、確認済みだけを完了とする条件は変わらない。

## 352. 列メニュー・要約と Vim モードの語を集約（GitHub #1118）

- 列見出し・要約26語と Vim モード2語を core の文言表に移し、Python で移行前の 182a2ae の application と照合。計168文字列が同一。日本語・英語で同じ空欄の語も、スペイン語や韓国語では文脈によって異なるため、語を分け同じ訳だけ match の枝を共有した。
- core の *word.rs で ALL のある列挙型の引数なしの語と Self の一覧を比較し、§349 で足した FormulaAwaitIndex、FormulaView、FormulaLimit が一覧から漏れていたため追加。再照合で差なし。
- `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- wording::tests column_menu column_summary formula_preflight vim_mode` 計22件と app の vim_insert_and_toggle 1件成功。対象 clippy、rustfmt、git diff --check 成功。抑制追加なし。

## 353. 列の検査の規則（GitHub #1120）

- `cargo test --locked -p nene-ledger-core -- cell_rules filter_condition::tests` 8件成功。欠落、空欄、001、桁不足・超過、全角数字、符号、途中と前後の空白、改行などで最初の違反理由と絞り込みの一致を確認。任意指定で空文字と欠落を許し、数値への変換は行わない。先に各文字が半角数字か調べるので UTF-8 で3バイトの全角1文字は通らない。
- 初回のテストで判定メソッド名を holds に修正。対象 clippy、rustfmt、git diff --check 成功。抑制追加なし。

## 354. 列の規則と訂正後の再検査（#1076、2026-12-15）

- 列メニューから既存条件と組み合わせる。F1 で `:check 2 required digits=3 trim`、訂正後は `:recheck`。必須以外で空欄・欠落は任意。桁は半角数字の個数。前後空白を報告するだけで除去しない。1列を対象に最初の理由を表示する。訂正で行が突然消えないよう前回の集合を保持。手動非表示分は内数。
- X11 の仮想画面 1024×640 で 001、1、空欄、１２３、先頭空白付き012、欠落の6行。違反5件、元の3行目で桁数の理由。009 に訂正後も5件と修正済みを示し、再検査で4件、元の4行目で必須欄の空。初回は Esc が省略され、幅800の試験では件数も切れた。検査中の一般案内を F1 に縮めて再撮影し Esc まで確認。0件の試験で英語の画面を日本語で照合して失敗したため言語を固定。
- `cargo test --locked -p nene-ledger-application -p nene-ledger-core -p nene-ledger -- column_check row_query column_menu column_summary wording::tests cell_rules` と `--target x86_64-pc-windows-gnu` の実行で各37件成功。誤指定拒否、列メニューで100,001行の既存条件と併用、0件、再検査中止、非表示1件、全理由、保存前不変と保存後の全バイト比較。Windows の実画面は未確認。
- 同3パッケージの `cargo clippy --locked --all-targets --no-deps`、変更ファイルの rustfmt --check、git diff --check 成功。規則の永続化・共有と強調は対象外。

## 355. 公開版の Windows で商品コードと計算列を確かめる（#1080、2026-12-15）

- [公開版](https://github.com/hideyukiMORI/nene-ledger/releases/tag/v1.3.0) の Windows x64 ZIP を `sha256sum -c` で照合し展開。日英それぞれ設定の場所を分離。実行中の窓を `tools/winui.ps1` で操作し、1366×768 で開いた直後、文字コードの選択、式のプレビュー、確定後を確認。撮影のサイズ引数はコンマを含むため引用符で囲む。
- CRLF の架空の表で、先頭2件は日本語（CP932）で `コード,品名,単価,数量` に `001,鉛筆,120,2` と `007,ノート,275,3`、英語（UTF-8）で `Code,Item,Price,Qty` に `001,Pencil,120,2` と `007,Notebook,275,3`。詳細欄に 001 の3文字。F1 から「文字コードを選んで開き直す…」で現在の読み方を確認し Esc。
- コードを選んでいるとその右に列ができた。数量の先頭を選び直し、F1 の「式で列を作る…」で `税込 = ROUNDDOWN([単価]*[数量]*110%, 0)`、英語は `Total = ROUNDDOWN([Price]*[Qty]*110%, 0)`。プレビューを確かめ Enter。5列目に 264、907。残りの単価×数量は 185×1、315×4、198×2、75×1、145×5、220×3。203、1386、435、82、797、726 と表示。日英とも8件が各積を110倍し100で整数除算した結果と一致。撮影用入力と再生成した表の `cmp` も一致。保存、配布経路の更新、速度はこの試験の対象外。

## 356. 整数部の頭の 0 と小数第38位（#774・#1124、2026-12-15）

- 修正前に `cargo test --locked -p nene-ledger-application -p nene-ledger-core --no-fail-fast -- leading_integer_zeros` で読取失敗、数の件数1/2、数の昇順で小数表記が bad より後ろになる3件を再現。整数部の区切りと数字の有無を検査した後、頭の0を除いて桁数を判定。小数部は0も桁数に含む。文字列比較は原文。
- 読み取り修正だけでは 2e-38 の合計が None。DecimalSum の小数部上限が37で単独の 1e-38 でもあふれていた。小数部同士の加算があふれるとき整数部に先に ±1 を移し、合成時は逆符号の整数部と小数部を相殺してから桁合わせする。最終結果は従来どおり最も細かい桁で i128 に収まる場合のみ。
- 上記の絞り込みを `number_reading selection_stats row_query formula_number formula_parser comparison:: filter_condition decimal_sum decimal:: sort_key` にして48件成功。既存の上限試験は第39位で拒否し、第38位は正負の繰り上がり、打消し、順序、真の桁あふれを追加。clippy の変数名、複雑度、分岐の指摘を直し2パッケージの `cargo clippy --locked --all-targets --no-deps`、rustfmt --check、git diff --check 成功。
- 一時の照合器で DecimalSum を直接呼び、最初は仮数と桁を渡すだけの型、次に製品の Decimal も直接使用。`rustc --edition 2024 -C overflow-checks=on`。Python Random(774) で小数桁を [36,37,38,38,38] から選び、±1、±(10^桁−1)、絶対値10^桁未満の乱数の仮数を1〜6件、±2以内の整数、±1以内の6桁小数を混在。24,000組を混ぜて正逆で加算。Python の任意精度整数で桁をそろえた期待値と48,000通り一致（うち表現範囲外11,564）。整数部自体の途中の桁あふれは従来どおり。

## 357. 合計が桁あふれした組の最小と最大（#1126、2026-12-15）

- `cargo test --locked -p nene-ledger-application -- totals_keep_extremes`。2 と 1e-38 の選択で修正前は件数2、合計は桁あふれ、範囲なし。比較時に桁をそろえて i128 の範囲を超え、両端を捨てていた。集計と状態欄を Decimal::total_cmp に統一。
- 同パッケージの `-- selection_stats status_line::tests::totals totals_fold` で11件成功。正負の両順で合計の桁あふれと範囲を併記。5 と 5.0 では範囲を省略。cargo clippy --locked --all-targets --no-deps、rustfmt --check、git diff --check 成功。文言生成までの試験で窓の幅による省略は対象外。

## 358. F1 の条件の組み合わせ（#1128、2026-12-15）

- `:any 1 text = Tokyo; any 2 num not >= 100`。any は列をまたぐ1組の OR、filter と check は各々必須。not は直後の検査だけを反転する。ADR 0040 の2値論理に従い数として読めない文字・欠落も「100以上でない」に含む。誤った相手の値や繰り返した not は開始前に拒否。上限は全指定合わせて32。
- 初回の機能試験3件成功。clippy の複雑度を受け列指定と入力例を分離。日英共通の入力例追加時に通常検索でも例が出ていたため、typing_filters_and_enter で候補3件が1件になったことを確認。コロン入力の判定を戻し、any と :any を区別する試験を追加。
- `cargo test --locked -p nene-ledger-application -p nene-ledger -- column_check row_query column_menu query_results command_palette::tests::typing_filters command_palette::tests::chosen_commands` と Windows GNU ターゲットで各28件成功。複数一致時の重複なし、必須条件、列メニューの並べ替え結合、編集・再検査で2件から1件、Esc と元順保存。両パッケージの cargo clippy --locked --all-targets --no-deps、rustfmt --check、git diff --check 成功。

## 359. 絞り込みの行位置（#1130、2026-12-15）

- `cargo test --locked -p nene-ledger-application -p nene-ledger -- column_check row_query column_menu query_results column_summary value_picker` と Windows GNU の実行で各36件成功。40バイトの予算で5件、重複と順不同、拒否境界、非一致、旧上限を1件越えた配列を再確保せずに渡すことを確認。application の cargo clippy --locked --all-targets --no-deps、rustfmt --check、git diff --check 成功。
- [計測 §82](benchmarks.md) で変更前後に同じ100万・400万件を投入。配列の128 MiB 境界、X11 の実ファイルで進捗、中止と再実行、末尾移動を確認。並べ替えの鍵がある場合と一時ファイルへの退避は今回の変更に含まない。

## 360. 条件に必要な列の復号（#1132、2026-12-15）

- `cargo test --locked -p nene-ledger-application -p nene-ledger -- column_check row_query export_planning encoding_snapshot column_summary value_picker` と Windows GNU ターゲットで各57件成功。OR、NOT、検査、複数キーを合成した列位置、要約・値選択の参照列、列移動・追加行・追加列・編集・欠落のある表で対象セル1つだけを復号したことを検査。書き出しと文字コード検査は対象列の指定なし。
- [計測 §83](benchmarks.md) の同じ実ファイルで3条件を各3回。引数の数、変数名、試験の整数型の指摘を直し、対象2パッケージの cargo clippy --locked --all-targets --no-deps、rustfmt --check、git diff --check 成功。

## 361. 鍵を作るときに読めない行を数える（#1134、2026-12-15）

- `cargo test --locked -p nene-ledger-core -p nene-ledger-application -- row_query sort_spec sort_key comparison::` で29件成功。7行中5行が読めない鍵を含む例で両方のキーが欠落しても1回だけ数え、後続のキーと元の順を保つことを確認。両パッケージの cargo clippy --locked --all-targets --no-deps、rustfmt --check、git diff --check 成功。
- [計測 §84](benchmarks.md) で30万行の数・日付・複合キーを同じ入力で比較。3条件の結果ハッシュが各回一致。

## 362. 数値の要約と平均の中間計算（#1136・#1137、2026-12-15）

- 列の要約から明示的に数として見る。範囲切替と戻る操作を上に置き、既存の SelectionStats で数値とそれ以外を分けた。種類数を集計せず、先頭ゼロを変更しない。X11 の仮想画面で最初は列名を押したので矢印に座標を合わせた。001・３・-4・空欄・bad で最小−4、最大3、合計と平均0。全角数字を記号や指数と説明する文を6言語で修正。長い数は窓内で要約を広げる。
- X11 で 001 を 1e-38 に替えると合計は出ても平均が桁あふれ。`cargo test --locked -p nene-ledger-core -- averages_keep` でも None を再現。小数第7位以降がある場合は個数で割って丸め判定の1桁を残す。仮数を2倍せず、同じデータで再撮影し平均 −0.333333 を確認。
- 製品の decimal.rs を一時の照合器から呼び、Python Random(1137) の i128 範囲の仮数、小数7〜46桁、件数1・2・3・10・千万・u64最大・1〜百万の乱数で計5万組。Python 任意精度整数で b=件数×10^(桁−6)、(2×仮数絶対値+b) を 2b で整数除算して符号を戻す計算と全件一致。
- `cargo test --locked -p nene-ledger-application -p nene-ledger-core -p nene-ledger -- decimal::tests::averages selection_stats status_line::tests::totals column_menu column_summary value_picker wording::tests palette_layout` と Windows GNU で各47件成功。非表示時は合計4・平均2、全行ではともに0、戻る操作、ファイル不変、桁あふれ、正負の丸め境界。入れ子と試験の複雑度・変数名を直し、3パッケージの cargo clippy --locked --all-targets --no-deps、rustfmt --check、git diff --check 成功。

## 363. 式の入力補助の到達点（#885、2026-12-15）

- 親 Issue の列選択は #899・#1056（§249・323）、見出しのクリックは #905（§251）、関数名・薄い候補・引数案内は #913・#915・#917（§254〜256）、ひな形は #929（§261）。名前付きの式は ADR 0046 補足3で手動入出力に決定し #888・#889（§243・244）で実装。窓を閉じた後の自動履歴は別の #880。原本の隣や設定には自動で残さない。
- 公開タグと main の formula_complete.rs、column_task.rs の git diff は空。document.rs と command_palette.rs の該当操作、`formula_templates_leave_rates_and_the_other_column_to_the_writer` の挿入文字列と README を照合。操作例を追加し git diff --check 成功。処理の変更がないため上記の検証を再利用。

## 364. 頻度上位と原文からの抽出（#1140、2026-12-15）

- 列の要約と同じ集計で空欄と欠落を除き、原文ごとに数える。TopGroups に一意の文字列の UTF-8 と件数を渡し、同数は鍵の順。表示件数は5。値が少数でも 0%・100% に丸まって見えないよう <0.1%・>99.9% とした。計数上限を超えた場合や数の要約では順位を作らない。
- X11 1024×640 で9行（空欄1）のうち 001 が2件で25.0%、次の4種類が各12.5%。001 を選ぶと元の2・4行目だけを表示。1 は除外。改行入りの原文と ↵ を含む原文を混ぜ、セミコロンと改行を含む2件だけに絞れることを確認。同じ見え方になるので制御文字などを引用して表示し、実際の記号と区別する試験を追加した。
- `cargo test --locked -p nene-ledger-application -p nene-ledger-core -p nene-ledger -- top_groups column_values row_query column_menu column_summary value_picker wording::tests palette_layout` と Windows GNU の実行は各68件成功。順位計算の入れ子を整理し、3パッケージの cargo clippy --locked --all-targets --no-deps、rustfmt --check、git diff --check 成功。

## 365. 表示言語と字形（#1142、LANG-04、FR-034、ADR 0011）

- §351 の固定を解消。言語の試行・取消・確定も起動時と同じ希望を読む。X11 の画面の字段を非公開に直し、両対象 cargo clippy --locked（UI・application・app、--all-targets --no-deps）、rustfmt --check、git diff --check 成功。
- cargo test --locked -p nene-ledger-ui-x11 -p nene-ledger -p nene-ledger-application -- language frame_surface cairo_glyph_run cairo_text cairo_missing は 42 件成功。language_fonts_measure_content_and_chrome は全6言語で部品・本文・送り幅を確認。cargo test --locked --target x86_64-pc-windows-gnu -p nene-ledger-ui-win32 -p nene-ledger -- pen:: language は Windows で 5 件成功。language_formats_measure_each_probe は各地域名の DirectWrite の書式で正の寸法を確認。
- 両対象 cargo build --locked -p nene-ledger。Xvfb 1024×640、Noto Sans CJK 各地域版あり。骨直令返海葛・日简繁한Añ の CSV を6言語で開き、代表文字を目視。表 300×98 の画像は日英西が同じ、簡繁韓はそれぞれ異なる。英語から F1 → display language → zh-hans と入力、表の画素 SHA-256 の先頭は開始・Esc が 93aba984、試行・Enter が 150ee0fa。Windows でも同じ手順で英語→簡体字→英語→簡体字の画面と設定 language = zh-hans を確認。Windows の個々の漢字の形の差までは判定していない。

## 366. 全部の置換の内訳と表示言語（#1144、LANG-03）

- 開始時の言語の文だけを保持する経路を修正。背景での集計は一度。replacement_details_follow_language_before_and_after_delivery で結果の受取前に英語へ変更、受取後に全言語へ切替、再集計なし・確定前の編集なし・確定後の値を確認。初回はスペイン語の « » を英語と同じとした試験が失敗。各言語の正典の文と照合し、共通の検査はデータと警告に限定。
- 幅だけでは抜粋量が無制限になる結合文字を1024文字と8192文字で確認。前者は保持、後者は省略、途中で中止できる。短い文字列は従来の参照と比較。
- cargo test --locked -p nene-ledger-application -p nene-ledger -- replace replacing は Linux 60 件、--target x86_64-pc-windows-gnu を加え Windows 61 件成功。cargo clippy --locked（core・application・app、--all-targets --no-deps）、rustfmt --check、git diff --check 成功。

## 367. 保存順の絞り込みの表示位置（#1146、FIND-01、QLT-014）

- cargo test --locked -p nene-ledger-application -p nene-ledger -- filtered_ projected_ row_query row_visibility hidden_ find_scope projection は69件成功。filtered_masks_match_dense_rows_in_both_orders は6行の全抽出・全非表示・順逆の8192通りを単純な配列の両方向と比較。filtered_find_snapshot_shares_save_order_and_keeps_hidden_lines は再表示・絞り込み解除後も開始時の対応を確認。
- 試験の深い入れ子と数値型の暗黙補完を指摘され、順逆の呼び分けに分割。filtered_masks を再実行して成功。cargo clippy --locked（core・application・app、--all-targets --no-deps）、rustfmt --check、git diff --check 成功。変更前後の測定と構築時の負担は benchmarks §85。

## 368. 1回だけ現れる値の抽出（#1148、FILT-06、FR-009）

- 空欄・欠落を除く種類数から重複種類数を引き、頻度1の原文を既存の集合条件へ渡す。0件と集計上限超過時は条件を作らない。重複の抽出と同じく比較列は一つ。
- cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- column_menu column_summary column_values wording で Linux 34件と追加の column_summary_singletons 1件、--target x86_64-pc-windows-gnu で Windows 35件成功。初回に文字数の表示位置を固定した試験が失敗し、新しい並びで文字数と上位を確認。表示範囲で3件、全体で一度だけの2件から別列の条件を適用した1件、手動非表示維持とファイル不変を検査。
- cargo build --locked -p nene-ledger、Xvfb 1024×640。英語の列の要約で9行中6件、選ぶと 1・bad・002〜005 が残り、001 の2件と空欄が除外された。語の列挙と ALL の集合比較、cargo clippy --locked（core・application・app、--all-targets --no-deps）、rustfmt --check と git diff --check 成功。

## 369. 数値の読み取り率と数・日付の抽出（#1150、KEEP-08、FILT-02、RS-004）

- 数値の割合は空欄・欠落を除いた母数で上位頻度と同じ丸め。母数なしと0%・100%を区別。列の要約で読み取れた行・読めない行を選ぶと既存の列条件を差し替える。num と date の readable / unreadable はどちらも空欄・欠落に当たらない。判定は比較の鍵を共有。2024年と2023年の2月29日、全角数字、先頭ゼロ、誤った条件を試験。
- cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- column_summary row_query filter_condition column_menu と --target x86_64-pc-windows-gnu の Windows 実行で各50件成功。試験の入れ子を減らして column_summary_numbers_pick を再確認。cargo clippy --locked（同3パッケージ、--all-targets --no-deps）、rustfmt --check と git diff --check 成功。
- cargo build --locked -p nene-ledger、Xvfb 1024×640。9件、空欄1、欠落0で 7 / 8 87.5% と表示、Non-numeric 1 を選択すると bad の1行。元ファイル不変は上記のアプリ試験で照合。

## 370. 表示行の読み取り率と並べ替え（#1152、KEEP-08、ADR 0040）

- 列の見出しで「読み取り率を見て並べ替え」を選んだときだけ、対象を表示行に限って背景で判定。空欄と欠落を除いた母数を明記し、初期選択は文字順。比較方法を自動で変えない。
- cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- column_summary row_query column_menu column_check_menu wording は Linux と --target x86_64-pc-windows-gnu の Windows で各56件。7件から別列の条件と手動非表示で5件、母数3、数33.3%・日付66.7%、確定前後の位置と原文不変を確認。追加で Linux の column_menu_sort_rates は10001種類で値一覧を保持せず、昇降6通りの文と条件を照合。use の順序・試験の複雑度を直して再実行。cargo clippy --locked（同3パッケージ、--all-targets --no-deps）、語と ALL の照合、rustfmt --check、git diff --check 成功。
- cargo build --locked -p nene-ledger、Xvfb 1024×640。5件のうち空欄1、数25%、日付50%。日付昇順で 20230101、2024-02-29、bad、空欄、2023-02-29。後ろの3件は保存順。

## 371. 絞り込みの正規表現と範囲（#1154、FILT-02、ADR 0031・0040）

- text regex は標準検索の正規表現。長さ0は当たりに含めない。between は両端を含み、日付だけの上限は午前0時。壊れた式・範囲や逆転した上下限は NOT・any 内でも走査前に拒否。
- cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- row_query filter_condition find_query::tests::regex と --target x86_64-pc-windows-gnu の Windows 実行で各34件。全角数字、大小文字、区切り記号、長さ・数・日付、前の条件と未保存の編集の維持を確認。cargo clippy --locked（同3パッケージ、--all-targets --no-deps）、rustfmt --check、git diff --check 成功。
- cargo build --locked -p nene-ledger、Xvfb 1024×640。F1 で :filter 1 text regex ^a[0-9]+$; filter 2 num between 1..3; sort 2 num desc と入力。5行中 a2 と Ａ０１ の順。続けて :filter 1 text not regex [ は警告と入力例を表示し2行を維持。

## 372. 抽出と並べ替えの Windows 比較（#1156、BIG-15、QLT-014）

benchmarks §86 に実行方法、入力生成、正解のハッシュ、初回の待機上限と再計測の全区間を記録。16出力一致、入力不変。試験用コードを取り外して git diff --check 成功。

## 373. 表示順の出力の境界再利用（#1157、ADR 0017、QLT-008・014）

- cargo test --locked -p nene-ledger -p nene-ledger-scan -- scan_lookup visible_export windowing::tests と --target x86_64-pc-windows-gnu の実行で各15件成功。UTF-8・Shift JIS・UTF-16 LE/BE、引用内改行、閉じない引用符、空行、末尾、目印前後を従来と比較。予算1バイト、64 KiB 超、保持済みの行の中止を確認。
- 初回の長さ・複雑度と Debug 等の指摘を直し、境界検査を分離、短い行の分割を共用。cargo clippy --locked（scan・app、--all-targets --no-deps）、rustfmt --check、git diff HEAD --check 成功。make conformance は今回の差分外の application に CNF-001 が2件、CNF-003 が1件。#1159 に分離した。
- Windows で計時16出力、メモリ観測18出力を正解に照合。初回の比較は benchmarks §86、変更後と一時保持を無効にした比較は §87。

## 374. 集計の生成方法と1ファイル1宣言（#1159、RS-003・012）

- §373 で判明した CNF-001 の2件と CNF-003 の1件。Default を明示的な empty に変更、ProjectedMembers を分離。規約と検査は変更せず make conformance で775ファイル違反なし。
- cargo test --locked -p nene-ledger-application -p nene-ledger -- column_summary column_menu column_values projected_totals hidden_totals row_query は57件成功。cargo clippy --locked（core・application・app、--all-targets --no-deps）、rustfmt --check と git diff --check 成功。

## 375. 文字数・字幅・半角カナの検査（#1161、VALD-02・03・07）

- 文字数は Unicode スカラー値。全角2は既存の Shift JIS の符号長の数え方を使い、表せるかは別。半角カナは単語の選択と同じ U+FF66〜FF9F。句読点・中点を除く。重複規則・0・符号付き・全角の引数は拒否。6言語で理由を表示。
- cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- cell_rules column_check column_menu wording word_class と --target x86_64-pc-windows-gnu 実行で各29件成功。結合半濁点の試験で非 NFC の指摘を受け、同じ文字をエスケープして再確認。cargo clippy --locked（同3パッケージ、--all-targets --no-deps）、make conformance 775ファイル、語と ALL の照合、rustfmt --check、git diff --check 成功。
- cargo build --locked -p nene-ledger、Xvfb 1024×640。5行に :check 1 max-chars=3 max-width=4 no-half-kana を実行。ﾊﾟ、東京A、0001 の3行と各違反理由を確認。アプリ試験では先頭をパに直し :recheck で2件、元ファイル不変。

## 376. 違反セルの印と理由を同期（#1164、FR-027・VALD-03）

- Claude への表示相談を参考に左の編集印と枠を避けて下辺に破線。幅に収まる本数だけ描く。判定は表示記号に置き換える前の値または確定した編集を使う。途中で切れた行や未取得列は判定を保留。前回の抽出件数は :recheck で更新。
- cargo test --locked -p nene-ledger-application -p nene-ledger -- column_check frame_painter edited_cells_get_a_small_mark と --target x86_64-pc-windows-gnu で各34件成功。タブ始まり・欠落・空欄の破線9本→編集後6→Undo 9→解除0、原本不変。部分取得の試験で保持範囲の指定漏れ、空配列の型推論エラーを経て1列分の範囲を指定。clippy の冗長なクロージャも修正。
- cargo build --locked -p nene-ledger、Xvfb 1024×640 で §375 と同じ3違反を確認。ﾊﾟを x に変更すると当該セルだけ破線が消え、Ctrl+Z で復帰。未判定時の状態欄の区切りを整理後も描画は同じ。cargo clippy --locked（core・application・app、--all-targets --no-deps）、make conformance 775ファイル、rustfmt --check、git diff --check 成功。

## 377. 表示行の要約と書き出し前の符号検査（#1166）

- cargo test --locked -p nene-ledger -- column_summary encoding_inspection visible_export scan_lookup row_query と --target x86_64-pc-windows-gnu 実行は各32件成功。中止、表示位置と元の行、未保存の変更、原本変更、長い区間と上限を確認。全行の読み込みには保持を足さない。
- benchmarks §88 の計測用の入口を戻してから上記を実行。cargo clippy --locked（core・application・app、--all-targets --no-deps）、rustfmt --check、git diff --check 成功。

## 378. 数として見た列の四分位点（#1168、STAT-01）

- 数として読んだ値だけ保持。奇数は中央を除く上下半分、1個なら3点とも同じ。偶数は中央2値の中点を丸めない。合計や桁合わせの途中であふれる例を受け商と余りを別々に加算。1〜256件を全件整列した結果と照合し、上限超過時に順位を全て破棄。計測 §89。
- Python random.Random(1168)、i128 全域・両端・小整数・0、桁0・38・0〜38の5万組。共通桁の仮数の和を5倍、桁を1つ増やし末尾0を落とした任意精度整数と製品コードを照合。表現できない29500件を含め不一致0件。
- cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- wording decimal_midpoint quartiles column_summary selection_stats と --target x86_64-pc-windows-gnu で各35件成功。表示行と全行の中央値2→1、欠落・空・読めない値を除外。Xvfb 1024×640 で1〜8と bad、空欄を開き中央値4.5、Q1 2.5、Q3 6.5 を確認。表示相談は /design が権限管理のみ、通常相談も案を得られず既存形式に合わせた。
- フィールド公開範囲、単一パターン、関数長、試験の複雑さの指摘を修正。cargo clippy --locked（core・application・app、--all-targets --no-deps）、make conformance 776ファイル、rustfmt --check、git diff --check 成功。

## 379. 選択した行列の書き出し計画（#1170、SAVE-06・04）

- export_view と export_planning に表示順の列を渡し、元の表の列番号で問題を報告。矩形の欠けた欄は空にして幅を保つ。列全体は固定見出しを先頭に置き、本文選択は前書きから見出しをまたいでも本文だけ。複数範囲・本文0件・索引未完成は選択対象なし。操作の入口は別。
- cargo test --locked -p nene-ledger-application -p nene-ledger -- export_planning export_view visible_export encoding_inspection と --target x86_64-pc-windows-gnu で各37件成功。2行見出し、並べ替え後の2行、第3→第1列、列の欠落、絵文字のある編集と選択外の絵文字、追加行、通常出力を照合。引用符の試験のエスケープと引数数を修正。cargo clippy --locked（core・application・app、--all-targets --no-deps）、rustfmt --check、git diff --check 成功。

## 380. 選択範囲の書き出し操作（#1172、SAVE-06・04）

- /design は権限管理だけ。Claude の通常相談で出た案を参考に全行・表示行・選択を左右で替え、選択時に出力行数 × 列数と見出しの有無を表示。該当しない選択肢は省く。初期値は全行。選択の検査では失敗時にカーソルが移っても出力時の範囲を保持し、内容の版が異なる場合は中止。
- cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- export encoding_inspection wording と --target x86_64-pc-windows-gnu 実行は各81件成功。試験の型の import 漏れを修正。selected_export_writes_a_rectangle_or_whole_column_in_display_order は降順2×2と列全体4×1を読み戻した。selected_export_inspection_keeps_the_original_range_after_cursor_moves は絵文字3件のうち選択2件で出力なし、カーソル移動後も検査2件。別列だけなら Shift_JIS で書き出せた。
- cargo build --locked -p nene-ledger、Xvfb 1024×640、B2:C3 を選び F1 → export → Enter → 左で 2 × 2、End → Enter で別名指定。001,a と 002,b の LF 付き2行を cmp、原本も確認。cargo clippy --locked（core・application・app、--all-targets --no-deps）、make conformance 777ファイル、rustfmt --check、git diff --check 成功。

## 381. 並べ替えの比較方法・安定順・読めない行数（#1174、SORT-01〜03）

- row_query_sort_preserves_source_ties_across_every_split_and_direction。32行、各列5種×2方向、2列で100通り。分割点0〜32で後半を順・前半を逆に渡し、SortSpec.reference_order と結果の全位置、読めない鍵を持つ行数を照合。3300通り一致。並列実行の計測ではない。
- row_query_sort_exports_all_five_methods_in_both_directions。実ファイルで文字列、長さ、自然順、数、日付の昇降と複数キーの計11出力を事前に定めた行番号順と照合。02 と 2、a2 と a02 と a２、同日異表記は安定。単一キーで読めない数値・空欄・不正日付・欠落は両方向で末尾。原本不変。
- cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- sort_spec comparison natural_order row_query_ と --target x86_64-pc-windows-gnu の実行は各43件成功。cargo clippy --locked（同3パッケージ、--all-targets --no-deps）、rustfmt --check、git diff --check 成功。BIG-07 の外部退避は別項目。

## 382. 行の並びの疎な位置索引（#1176）

- 区間の正規化後に64区間ごとの開始位置を持つ。未確定の区間、累積長が収まらない場合はそれ以降の目印を作らない。split は区間を変更中のため従来どおり先頭から。row_order_sparse_boundaries_survive_split_restore_and_undo で長さ1〜3の205区間と原本の末尾、挿入・削除・復元・取消の各段階で全位置からの1行と最大9行を配列と照合。
- cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- row_order row_change moving_rows deleting_across save_planning projected_export selected_export visible_export と --target x86_64-pc-windows-gnu で各73件成功。試験データの行番号重複を修正、入れ子・引数名の重なり・固定長区間の指摘を解消。cargo clippy --locked（同3パッケージ、--all-targets --no-deps）、rustfmt --check、git diff --check 成功。計測は benchmarks §90。

## 383. 全行の並べ替えを1手の編集にする（#1178、SORT-04、ADR 0040 決定2）

- 手動非表示なし・並べ替えだけ・本文の全位置が1回ずつ・見出しを除外・索引完了・本文10万行以内を確認してから変更。本文を見出しの前後に分けて戻す。通常保存・操作の入口は変更しない。
- apply_sorted_rows_checks_all_permutations_and_header_locations は本文5行の120通り×見出しなしと1〜3行の各6位置で2280例。位置と見出しを照合、元と同じなら無変更、他は1回で取消。追加行・編集・Undo/Redo、重複、欠落、見出し混入、範囲外、絞り込み・手動非表示を別途検査。
- cargo test --locked -p nene-ledger-application -- apply_sorted_rows moving_rows undo_row deleting_across row_change row_order query_results と --target x86_64-pc-windows-gnu は各15件成功。cargo clippy --locked（core・application・app、--all-targets --no-deps）、rustfmt --check、git diff --check 成功。

## 384. 区間の多い保存順の行境界（#1180）

- ScanLookup で表示順または保存順の区間数が64を超えるときに、1行の照会と接頭辞の照会で同じ保持を使う。原文と境界は16 MiB、512区間まで。64と65区間、4符号化、長い行と中止を検査。
- cargo test --locked -p nene-ledger -- saving:: scan_lookup selected_export visible_export row_query_ column_summary と --target x86_64-pc-windows-gnu の実行は各56件成功。cargo clippy --locked（core・application・app、--all-targets --no-deps）、rustfmt --check、git diff --check 成功。計測用の入口を除いてから検証。Windows 実測と照合は benchmarks §91。

## 385. 保存で離れた短い区間を写す（#1182）

- cargo test --locked -p nene-ledger-store --test saving は Linux 37件、--target x86_64-pc-windows-gnu 実行35件成功。saving_distant_short_copies_reads_bounded_blocks_and_preserves_exact_bytes で要求の位置と長さ、境界をまたぐ出力と逆方向の再利用を照合。原本が途中で切れたときは SourceShrank、出力・一時ファイルなし。既存の取消・中断・失敗・原本変更試験も成功。
- 試験で数値の型の既定値に頼ったシフトを明示的な長さに修正。cargo clippy --locked -p nene-ledger-store --all-targets --no-deps、rustfmt --check、git diff --check 成功。Windows の一時の release 計測用入口は復元。計測は benchmarks §92。

## 386. :apply-sort で表示順を保存順にする（#1184、SORT-04）

- F1 に入力すると6言語で反映・Ctrl+Z・Ctrl+S を予告。/design は権限管理のみ。Claude の通常相談を参考にした。§383 の条件を満たす場合だけ1手の未保存の変更にする。README の並べ替えの比較説明の重複も解消。
- cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- apply_sort row_query_edits wording と --target x86_64-pc-windows-gnu で各16件成功。通常の Ctrl+S は元順。適用の取消、絞り込み中の拒否、適用・Undo・Redo・保存を検査。関数の長さを直して cargo clippy --locked（同3パッケージ、--all-targets --no-deps）、rustfmt --check、git diff --check 成功。
- cargo build --locked -p nene-ledger、Xvfb 1024×640。第2列を数の降順にして :apply-sort。先頭コードは002、Ctrl+Z で001、Ctrl+Y で002。Ctrl+S 前は原本、後は002、001、003、004の順で cmp 成功。同値と先頭ゼロを保持、読めない値は末尾。10万行の別名保存時間は benchmarks §91–92。

## 387. 絞り込んだ本文の一括削除（#1186、FILT-03）

- 確認時の版と投影を照合。条件がない場合、0件、本文全体、重複、見出し混入、範囲外、本文10万行超を拒否。手動非表示は対象外。残る行の識別子を保存順に戻して表示条件を解除し、行の差分を一手で記録。ファイルへの書き込みなし。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-application -- filtered_deletion apply_sorted_rows moving_rows undo_row deleting_across row_change row_order query_results` 各19件成功。合成本文10万行で交互5万行を除き末尾位置と Undo を確認。本文100001行では拒否。複数見出しの位置変更、手動非表示の追加行とその編集、Undo/Redo の正味件数、同数の別投影を検査。
- 初回は索引完了済みの5行に再度完了を通知した試験が失敗。最初から指定件数で文書を作るように修正。Clippy の試験の複雑度超過は版の照合を分離し、見出しと表示状態を組で比較。最後の組への変更後は当該1件を両環境で再確認。application・core の clippy、rustfmt、git diff --check 成功。

## 388. 表示中の抽出行を件数確認後に削除（#1188、FILT-03）

- F1 で `:delete-filtered` を決定し、表示された件数を入力して再決定。件数込みの貼り付けでは確認画面まで。誤入力は再確認。Esc は取消。§387 の照合後に削除し、Ctrl+S まで原本を維持。README に抽出後の編集と制約を明記。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- delete_filtered apply_sort row_query_edits wording` 各17件成功。初回 Clippy の関数行数と一字の検索を修正し、行操作へ分離後に再検証。Windows の起動コマンド展開前に試行した分は起動せず、展開後に実行。3パッケージの clippy、rustfmt、git diff --check、Linux ビルド成功。
- X11 仮想画面で合成 CSV 4行に `:filter 2 num = 2`。案内に2行と Esc を確認し取消、再度開いて2を入力。002・004 → Undo で全4行 → Redo。保存前は元の全バイト、Ctrl+S 後は見出しと002・004の期待バイトに cmp で一致。

## 389. 編集行の逆引き（#1190、BIG-13・SORT-04・FILT-03）

- RowOrder が64区間超または64件超の追加行区間を持つときだけ番号からの逆引きを用意。連続番号の先頭を二分探索し、途中なら行の同一性を順引きで確認。正規化のたびに再構築。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- row_order apply_sorted_rows filtered_deletion delete_filtered row_change moving_rows deleting_across save_planning projected_export selected_export visible_export` 各82件成功。境界試験で逆引きも照合し、追加1000行から4行ごとに1行を除いた逆順と原本の開区間を確認。3パッケージの clippy、rustfmt、git diff --check 成功。
- benchmarks §93 に32行・10万行の構築、検索、欠番の比較と記憶量。置換の最初の計測は位置が先頭に偏ったため分散させた条件を追加。

## 390. 元の形式で保存する表示行の並び（#1192、FILT-03）

- 既存の表示行書き出しと同じ座標から、見出しを含む別ファイル用の RowOrder を取得。保存順や表示条件は変更しない。完了索引と表示条件が必要。表示本文0行、10万行超、重複、範囲外を拒否。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- visible_copy_order row_order apply_sorted_rows save_planning projected_export selected_export visible_export` 各72件成功。見出し2行・手動非表示・編集した追加行・表示順と版を検査。引用符・カンマ・先頭ゼロ・混在改行を含む2行の逆順、手動非表示後1行、通常保存2行をバイト照合。100001件の試験に範囲外の位置が含まれていたため全件有効に直し両OS各1件再確認。3パッケージの clippy、rustfmt、git diff --check 成功。

## 391. 表示行を元形式で別ファイルに保存（#1194、FILT-03）

- F1 の `:save-visible` で見出しと表示本文1〜10万行を別ファイルに保存。別ファイル専用の原本照合と保存先の印、通常保存の文字コード検査・計画・一時ファイルを共用。表示と未保存の編集を維持。README と FEATURES 更新。機能表225個の番号重複なし、取り下げを除きフェーズ1は124件中77件確認済み。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- visible_copy visible_export selected_export exporting:: export_format wording` 各36件。その後追加した visible_copy_euc 各1件も成功。BOM、混在改行、引用符、未保存編集、手動非表示、同一原本の拒否、途中中止と選択後に保存先が出現する競合を検査。EUC-JP の往復注意は既定取消なら作らず、明示続行で出力後も手元は編集を保持しUndo可能。3パッケージの clippy、rustfmt、git diff --check、Linux ビルド成功。
- X11 仮想画面で4行から2行を選び、保存先の2/4とUTF-8、出力後も元の題名と表示行を確認。原本と別ファイルを各期待バイトと cmp で照合。Windows のネイティブダイアログは未操作。

## 392. 数値の等幅分布（#1196、STAT-02）

- 最小・最大を中点で2度分け、内部の境界は右、最大は最後に含める。同値のみなら先頭に全件。数値なし、保持上限超過、境界が表せない場合は分布を出さない。四分位点の計算には影響しない。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- histogram quartile column_summary decimal_sum` 各25件成功。幅1〜257、正負と混在小数桁を整数の商と照合。Clippy の試験の入れ子超過を生成処理の分離で解消し、該当各1件再確認。3パッケージの clippy、rustfmt、git diff --check 成功。
- benchmarks §94 に数値1048576件の分布計算と四分位点の時間。

## 393. 数値要約のヒストグラム（#1198、STAT-02）

- 等幅の4区間（全件同値なら1区間）ごとに、最大件数に対する棒の長さと右端の件数を表示。0件は背景のみ、正の件数は切り上げ。区間端は丸めず、長いラベルは領域内で切る。6言語の見出し・上限表示を更新。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- histogram quartile column_summary column_menu wording` 各39件。共通の試験処理に分布の検査を足すと比較候補の試験にも掛かったため数値要約だけに移動。全角数字に対する表記の注意1行を含めて検査位置を修正。Clippy の試験変数名の類似を解消。3パッケージの clippy、rustfmt、git diff --check、Linux ビルド成功。
- X11 仮想画面で −4〜4 と空欄・非数値がある列を開き、数値要約の末尾で [−4,−2)、[−2,0)、[0,2)、[2,4] の順に3・2・0・3件、同じ最大幅2本と0件の背景を確認。

## 394. 小数桁が同じときの比較（#1200、STAT-01・02、SORT-02）

- Decimal.total_cmp は scale が同じなら符号付きの仮数をそのまま比較。桁が異なるときは既存の商・余りによる比較。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- decimal sort_key selection_stats histogram quartile column_summary row_query_sort` 各50件。仮数7種の全組と桁6種で294組、既存の固定乱数と境界を照合。試験の入れ子を減らして当該各1件再実行。3パッケージの clippy、rustfmt、git diff --check 成功。
- benchmarks §95 で1048576件の四分位点とヒストグラムを比較。

## 395. 列ごとの見方を保持（#1202、KEEP-08）

- 手動幅と比較方法を列IDで保持し、保存成功後に残る列を共通処理で付け替える。文字列が既定。sort・filter・any の方法の省略だけを展開。明示指定と値の空白は維持し、変更履歴や保存値に加えない。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- column_view row_query column_menu manual_column_width resized_width column_move` 各48件。初回各43件後、初期化が61行になる指摘を受けて手動幅と見方を ColumnViews にまとめ、幅・列移動の対象を拡大。追加、削除、Undo、移動、保存、文字列へ戻す、無効な指定、複数条件の展開を確認。内部型で重複した可視性指定を修正。3パッケージの clippy、rustfmt、make conformance（778ファイル）、git diff --check 成功。

## 396. 列の見方を変更・確認（#1204、KEEP-08）

- F1 の `:as 2 num` で数、date で年が先の日付、text で既定の文字列に戻す。`:as 2` は現在の設定を表示。入力した sort・filter・any の比較方法省略時だけ補い、既存の表示と明示指定を維持。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- column_view row_query column_menu wording` 各50件。初回は編集のないCtrl+Sの開始を待つ試験が失敗し、書き込みが始まらないことと別名保存後の両ファイルの一致を確認する形に変更。試験の複雑度指摘を解消。3パッケージの clippy、rustfmt、git diff --check、Linux ビルド成功。
- X11 仮想画面で `:filter 2 = 2` が 2 の1件、数の指定直後も1件、再実行で 2 と 02 の2件。設定の照会は num、原本のバイトは cmp 一致。

## 397. 日付の読めた件数と範囲（#1206、KEEP-08）

- 既存の日付の読み取りと同じ年先頭の規則。日付専用の走査では元の文字列を保持せず、件数と最初・最後の日時を保持。空欄と欠落は通常の要約と同じ扱い。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- date_summary date_reading column_summary column_menu row_query_readability` 各31件。うるう日の午前0時・日本語表記・23時59分59秒、不正日・24時、空欄・欠落、日付なし10002件（10001種類と4097バイトの値）で値の一覧を保持していないことを確認。3パッケージの clippy、rustfmt、make conformance（779ファイル）、git diff --check 成功。

## 398. 列の見方と要約の初期表示（#1208、KEEP-08）

- 指定済みの見方で要約を開く。日付は空欄・欠落・読み取り率・最初と最後の日時を表示し、読めた行と読めなかった行を抽出。通常の文字列要約に戻っても列設定は保持。README と機能表に反映（フェーズ1の124件中78件確認済み）。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- column_view column_summary column_menu date_summary row_query_readability wording` 各42件。表示対象の変更で50.0%と66.7%、不正日だけの抽出、数値要約と文字列への復帰を検証。行数超過はメニューの操作処理を分け、試験の反復変数の型明記後にLinux当該1件再確認。3パッケージの clippy、rustfmt、git diff --check、Linux ビルド成功。
- X11 仮想画面で最初は長い日時で列幅が広がりクリック位置を外した。実位置に合わせ、4行のうち空欄1、日付2/3、最初2024-02-29 00:00:00、最後2024-03-01 07:00:00 を確認。不正日を選んで2025-02-29だけを表示。

## 399. 条件名を使う絞り込み式（#1210、FILT-02）

- `:where (a | b) & !c; a 1 text = Tokyo; b 1 text = Kyoto; c 2 num >= 100`。括弧、否定、AND、OR の順。値の記号は式から独立。定義か参照だけの条件・重複・不正な木は拒否。括弧と否定は合計32段以内、構築後にも Filter の深さを検査。全体の節は従来どおり32個以内。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- row_query column_view filter_expression filter:: column_check` 各49件。初回各43件後、複雑度・試験の入れ子・文末の指摘を解消。特別な節と列指定の解析、条件の生成、木の組み立てを整理し check の位置を保持。4式×8通りの真理値、参照列、正規表現、範囲、通常条件、降順、深さ32・33・100000を照合。3パッケージの clippy、rustfmt、make conformance（780ファイル）、git diff --check 成功。

## 400. 式を保つ見出し操作と表示行の削除（#1212、FILT-02・03）

- where と any の対象列にも印を出す。チェック項目の選択と個別解除は従来の filter に限定。where 単独でも削除前の件数確認を使う。F1 例と誤入力時の案内、README を更新。FEATURES 225 ID の重複なし、取り下げを除く第1段階124件中79件確認済み。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- row_query column_view query_results filtered_deletion delete_filtered` 各46件成功。列別の数値比較・正規表現・範囲・空欄・見出し降順・式の誤入力・削除・Undo。3パッケージの clippy、rustfmt、cargo build --locked -p nene-ledger、git diff --check 成功。Xvfb 1024×640 で F1 の例と演算子、`:where (a|b)&!c; a 1 = 001; b 2 = 02; c 1 = 004` の見出し2列の印、結果001・003を目視。元ファイルを cmp で照合。

## 401. 行処理の中止後の回収（#1214、BIG-06）

- 中止した仕事を実行中の欄から外し、通知とタイマーで終了済みの場合に限って回収する。結果は破棄。次の行処理・保存・書き出し・再読込と破棄時には従来の Drop で待つ。数値要約の完了処理に重ねた Esc の計測は benchmarks §96。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger -- row_query column_view column_summary column_menu save_visible delete_filtered apply_sort` 各24件。row_query_escape_closes_before_worker_and_discards_late_result は作業側を通信で止め、画面が先に閉じること、中止要求、終了後の回収、表示と原本の不変を確認。rustfmt、cargo clippy --locked -p nene-ledger --all-targets --no-deps、cargo build --locked -p nene-ledger、git diff --check 成功。

## 402. Windows での抽出と数値順の比較（#1216、BIG-15）

- Linux に DuckDB CLI と Python モジュールはなく、Windows 用 CLI を一時取得し公開ハッシュ照合。計測スクリプト生成時の引用符エラーを修正。`cargo test --release --locked --target x86_64-pc-windows-gnu -p nene-ledger --no-run` で §86 の一時試験を作成後、ソースを元に戻した。Windows の同一ディレクトリで予熱と5回を実施。PowerShell の Get-FileHash、Python の read_bytes で正解と照合。benchmarks §97、git diff --check 成功。

## 403. 変換の要らないセルを借りる（#1218、BIG-15・SAVE-06）

- core の value_bytes が借用か変換かを決める。所有が必要な value はその結果を所有化し、一覧と出力は直接復号する。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- value:: records:: export_planning row_query visible_export column_summary save_visible` 各105件。Windows は起動用の変数未設定を直して実行。3パッケージの clippy、rustfmt、cargo build --locked -p nene-ledger、make conformance（780ファイル）、git diff --check 成功。Windows の入出力照合と実測は benchmarks §98。

## 404. 行の複製を省く（#1220、BIG-15・SAVE-06）

- ページ参照と一括読み取りの両方で、位置と切り詰めの有無を記録後にバイト列とセル位置を移す。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-scan -p nene-ledger -- scan_lookup record_page windowing row_query visible_export save_visible apply_sort` 各28件成功。両パッケージの clippy、rustfmt、cargo build --locked -p nene-ledger、make conformance（780ファイル）、git diff --check 成功。Windows での計測と照合は benchmarks §99。

## 405. 一致行のビット列（#1222、FILT-02）

- 行数を先に受け取り、保存順に一致行を追加。64行単位の語と512行ごとの累計で一致件数と表示位置を求める。重複・逆順・範囲外は拒否。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-application -- matching_rows` 各1件。10行数×10間隔を配列と照合。初回の clippy で型変換・桁区切り・試験の複雑度を修正後、両 OS とも成功。application の clippy、rustfmt、make conformance（781ファイル）、git diff --check 成功。1222万行の比較は benchmarks §100。

## 406. 保存順の絞り込み結果の切り替え（#1224、FILT-02・03、SAVE-06）

- 保存順の走査で一致が多い場合だけビット列へ移す。表示と選択集計、手動非表示、再表示、削除、書き出しが同じ対応を使う。
- Linux と Windows GNU の `cargo test --locked -p nene-ledger-application -p nene-ledger -- row_query query_results projected_rows hidden_rows matching_rows visible_export save_visible apply_sort delete_filtered filtered_deletion export_planning` 各84件。初回は同値だけの並べ替えを適用可能と想定した試験を修正。両形式で2万行の全位置、見出し、非表示3区間、削除対象、選択集計を照合。両パッケージの clippy、rustfmt、make conformance（782ファイル）、git diff --check 成功。Linux 2000万行と Windows 30万行は benchmarks §101。

## 407. セル詳細に全角2換算の桁数（#1226、JP-04）

- max-width と同じ数え方。6言語で文字数・保存時のバイト数や表せない字の警告に続ける。切り詰めた行の部分値は数えない。README、FEATURES 更新。第1段階124件中80件確認済み。
- Linux と Windows GNU の `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- pane detail_painter wording cell_rules encoded_lengths` 各58件。初回は韓国語の警告の期待値も更新。英語等を短縮し操作案内との間を空けた後も各58件。3パッケージの clippy、rustfmt、cargo build --locked -p nene-ledger、make conformance（782ファイル）、git diff --check 成功。
- Xvfb で Ctrl+Shift+U では開かず F6 で確認。1024×640 の英語で Aｱ山 は3文字・UTF-8で7バイト・4桁、末尾 b 入力で4・8・5。初回は幅の説明が切れたため短縮後に再確認。470×530 では操作案内を優先し文字数の途中で切れる。取消後の原本を cmp で照合。

## 408. 詳細の幅に応じた短い表示（#1228、JP-04）

- 補助欄の幅に収まらなければ6言語の短い単位を使い、さらに狭ければ行列の位置を省略。異常行と表せない字の警告を優先。編集中に操作案内がペインの半分を超えると Enter と Esc に短縮。
- §407 と同じ cargo test --locked で初回 Linux 58件。関数の長さと型の複雑度を直し、通常表示を十分な幅で確認する試験と狭い表示の試験を分け、Linux と Windows GNU 各60件。3パッケージの clippy、rustfmt、cargo build --locked -p nene-ledger、make conformance（782ファイル）、git diff --check 成功。Xvfb で1024×640は従来の案内、470×530は編集中 4 ch · 8 B · W 5、取消後 3 ch · 7 B · W 4。入力を cmp で照合。

## 409. JIS X 0201 の図形文字と空白（#1230、VALD-07）

- `:check 1 jis0201` は [Unicode の旧対応表](https://www.unicode.org/Public/MAPPINGS/OBSOLETE/EASTASIA/JIS/JIS0201.TXT) の158文字を採用。表の SHA-256 は 3f26a4c8c083cb6303dcdfcac2b73e8119c1cc1a7da1736fc7435f6efbd037de。ローカルの glibc JIS_X0201 はカナの対応が異なる（0xB1 をアへ写す）。ここでは半角のｱとする。全 Unicode スカラー値を実装の関数に通し、対応表の第2列と集合差が空であることを Python で確認。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- cell_rules column_check wording row_query filter_condition` 各66件。違反3行から修正後2行、U+30A2・005C・1F600 の理由と原本不変。初回 Linux 66件後に真偽値の数の指摘を受け文字集合を列挙型に整理。両 OS 試験後に代入の文末を調整。3パッケージの clippy、rustfmt、make conformance（783ファイル）、git diff --check 成功。

## 410. 列の規則に正規表現を指定（#1232、VALD-02・03）

- `:check 1 regex=^A[0-9]+$`。標準の検索と同じ非空一致。空欄や欠落には required を併用できる。入力時に作った式を共有し、集計完了時の検査条件の再解析をなくした。6言語に理由を追加。
- Linux と Windows GNU で `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- cell_rules column_check wording row_query filter_condition query_results` 各69件。空式・重複・不正な式を拒否。5行中2行違反、修正後1行、必須で2行、原本不変。所有権の移動とフィールド公開範囲の指摘に対応し、取得用メソッドに整理後も各69件成功。3パッケージの clippy、rustfmt、cargo build、make conformance（783ファイル）、git diff --check 成功。

## 411. 許可値を列挙する検査（#1234、VALD-02・03）

- `:check 1 required one-of=001,X,"A,B",Blue Sky`。CSV の既存規則で読み、空白や文字幅を保つ。空欄・欠落は required で判定。列挙は最後に置く。6言語の理由と one-of・regex の入力例を追加。
- Linux と Windows GNU の `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- cell_rules column_check wording row_query filter_condition query_results column_values` 各76件。試験データの引用を修正し Linux 75件後に解析の複雑度を下げ、上限試験を追加。8行中3行違反→修正後2行→必須で3行、原本不変。1万件、4096バイト、全体1 MiB の制限、重複と空要素、閉じない引用を確認。3パッケージの clippy、rustfmt、cargo build、make conformance（783ファイル）、git diff --check 成功。

## 412. 数値と日付の書式検査（#1236、VALD-02・03）

- `:check 1 num` と `:check 2 required date`。比較の読み方は絞り込みと共有。数値・日付を重複指定したら拒否。判定の理由を6言語で追加。
- Linux と Windows GNU の `cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- cell_rules column_check wording row_query filter_condition query_results comparison:: date_reading number_reading` 各87件。比較の unreadable と行位置を照合。001・負の小数・閏日・不正日・空欄、修正と再検査、原本不変。clippy が指摘した試験の列番号に usize を明示し column_check_readings を両 OS 再実行。3パッケージの clippy、rustfmt、make conformance（783ファイル）、git diff --check 成功。

## 413. 複数列を一度に検査（#1238、VALD-02・03）

- `:check 1 num; filter 3 = x; check 2 date`。通常条件に合い、いずれかの指定列に違反する行を1回ずつ表示。カーソル位置の違反か最初の未修正の違反を表示する。未取得セルがあれば行全体を修正済みとは扱わない。
- Linux と Windows GNU の `cargo test --locked -p nene-ledger-application -p nene-ledger -- cell_rules column_check wording row_query filter_condition query_results column_menu filter_expression` 各60件。5行中3行・違反4セル、カーソル移動と理由、編集後3セル、Undo・Redo、再検査、並べ替え、原本不変。同一列の二重指定と範囲外を拒否。両パッケージの clippy、rustfmt、cargo build、make conformance（783ファイル）、git diff --check 成功。

## 414. 検査規則を呼び戻す（#1240、VALD-02、FR-027）

- F1 の `:checks` は検査節だけを編集欄に戻す。Enter は現条件を維持して検査を更新。Esc は破棄、Ctrl+C は別表でも使える `:check` を渡す。ファイル・設定の変更なし。
- 初回の Document 型参照を修正。Clippy の長い関数・テストの複雑さ等を解消し入力解決を CommandPalette に集約。cargo test --locked -p nene-ledger-application -p nene-ledger -- cell_rules column_check wording row_query filter_condition query_results column_menu filter_expression command_palette は Linux と Windows GNU 実行で各114件成功。検査なし、編集、取消、sort 混入拒否を含む。同2パッケージ cargo clippy --all-targets --no-deps、rustfmt --check、make conformance（783ファイル）成功。
- X11 仮想画面で `:check 1 num; filter 3 = A; check 2 date` から呼び戻し、Ctrl+C、Esc、F1、Ctrl+V で `:check 1 num; check 2 date` を確認。Enter で A の2行から B も含む3行に。原本 cmp 一致。

## 415. 検査規則の交換形式（#1242、FR-027、ARC-009）

- ADR 0008 に形式と移行規則を明記。共有用の field 行から検査欄を組み、既存 RowQuery で全体を検証。制御文字、別操作や列の重複を拒否。画面検討で /design は権限管理のみと判明し、通常の助言から未適用・上書き拒否の明示を後続要件にした。
- 初回の公開列挙子の説明不足、Clippy の Errors 節・テストの型推論を修正。cargo test --locked -p nene-ledger-application -p nene-ledger -- check_file column_check wording row_query filter_condition query_results column_menu filter_expression command_palette で Linux・Windows GNU 各117件成功。check_file_limits は32/33列と1 MiB 境界、round_trip は BOM・CRLF・末尾改行なし・引用・空白を確認。application の cargo clippy --all-targets --no-deps と make conformance（784ファイル）成功。

## 416. 検査規則の新規保存と読み込み（#1244、VALD-02、FR-027）

- :save-checks は有効な検査を同期済みの一時ファイルに書き、新しい名前だけをハードリンクで作る。対応しない媒体は保存失敗になり、作業中の中断や一時名の削除失敗では一時名が残り得る。:open-checks は版・サイズ・規則と列を検証し編集欄へ。Enter まで表に適用しない。Windows は OS の選択画面、X11 は同じフォルダの 元の名前.checks.txt。6言語。
- store 試作の3件は通ったが CNF-015 が書き込みを拒否。試作を撤去し ADR 0046 の式ファイルと同様、OS アダプターが小さなテキストだけを扱い、意味は共通の check_file が担当。規約・依存・抑制追加なし。Clippy の文書・エラー処理・長さ・OS 分岐とテストの PathBuf 参照を修正。
- cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- check_file column_check wording command_palette で Linux・Windows GNU 各83件成功。check_files の3件で同時作成の一方だけ成功、ハードリンク先保護、上限・不正 UTF-8・版違い・規則違反を確認。両対象の変更パッケージで cargo clippy --all-targets --no-deps、make conformance（787ファイル）成功。
- X11 仮想画面で保存、同名拒否、:clear、再読込、Enter を確認。同名の案内を移動・改名に直して再確認。Windows 実機の試験では既存ツールのコンボ欄指定と UI Automation の Edit・ComboBox 検索は保存画面に合わず、一時スクリプトで対象 PID 配下の Pane（Edit 1001）に WM_SETTEXT。開く画面は既存コンボ指定が成功。両 OS で A の2行から num・date だけを保存、解除後に4行のまま読込み、確定で B を含む違反3行。規則ファイルは両 OS 同一、CSV は元のまま（cmp）。

## 417. Windows の保存ダイアログ操作（#1246、QLT-013）

- §416 で判明した dialog:name の失敗に対応。従来のコンボ欄がない場合に対象ダイアログ内の FileNameControlHost → Edit 1001 を確認し、指定 PID に限って WM_SETTEXT。PowerShell 5.1 用 UTF-8 BOM 維持。
- 4089715 の Windows 実行ファイルと変更後の tools/winui.ps1 をテスト専用の場所に置き、powershell.exe -NoProfile -File 経由で §416 と同じ5行 CSV の保存・読込を実施。「規則を新しいファイルに保存」「検査規則を読み込む」を確認。規則・原本とも cmp 一致、保存・未適用・適用の3画面の比較用切り出しは §416 と compare -metric AE で差0。git diff --check 成功。

## 418. 検査結果のセル一覧と移動（#1248、VALD-03、FR-027）

- 検査の抽出行・修正と再検査（§413）に F1 :faults を追加。状態欄と同じ判定で各列の先頭の違反・未判定を表示。矢印と Enter で移動、判定が変わっていたら更新だけ。/design は許可管理のみで通常相談の未判定を区別する案を採用。
- cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- column_check wording command_palette は Linux・Windows GNU 各79件成功。column_check_faults_reveal_the_chosen_column_and_refresh_after_edits で2件目へ移動、修正、Undo、原本不変。column_check_faults_keep_unread_fields_separate_and_reject_stale_jumps で途中行・古い候補・修正済み。初回は検査列への自動移動を考慮せず開始列を誤認、左へ移動して初期位置を確認する試験に修正。作業場所が画像フォルダのままだった Windows コマンドはリポジトリで実施。Clippy の must_use と試験の複雑さを修正、同3パッケージ clippy、make conformance 成功。
- X11 仮想画面で元2行目の1列目と2列目に数値・日付の理由、下キーで候補選択、確定で2列目の選択枠を確認。CSV は cmp 一致。

## 419. 絵文字表示の検査（#1250、VALD-07）

- [UTS #51](https://www.unicode.org/reports/tr51/) に沿って既定の絵文字表示（直後 VS15 を除く）、Emoji + VS16、キーキャップ、絵記号の ZWJ 結合を検出。表示指定のないテキスト記号は通す。正規の絵文字列かどうかを厳密に判定する用途は対象外。規則作成時だけ既存の正規表現を組み、ASCII の値は照合を省く。
- 一時の Rust 比較器を core の rlib とリンクし、公式 emoji-test.txt の符号位置列を文字列に直して CellRules::emoji_query へ。[16.0](https://www.unicode.org/Public/emoji/16.0/emoji-test.txt) の fully-qualified は3781/3781。照合器の Unicode 16 だけでは [18.0](https://www.unicode.org/Public/emoji/latest/emoji-test.txt)（2026-04-30、SHA-256 8f3735cda1f92a779d78af67cf86066bb1f07143dc22f2ac29394d9bc57ab21a）の3947/3963。追加16字を補い3963/3963、minimally-qualified 1029/1029、component 9/9、unqualified 36/243（通常表示の文字は許可）。全スカラー値を一字ずつ同じ式で調べ [18.0 Emoji_Presentation](https://www.unicode.org/Public/18.0.0/ucd/emoji/emoji-data.txt) の1228字と対称差0。
- 規則の解析は Clippy の複雑さ指摘で設定を分離。cargo test --locked -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- column_check wording cell_rules check_file は Linux・Windows GNU 各37件成功。column_check_emoji_distinguishes_keycaps_and_rechecks_edits でセル移動、修正、空欄、再検査、原本不変。3パッケージの clippy と make conformance 成功。

## 420. 保存と同じ CP932 の検査（#1252、VALD-07）

- F1 :check 2 cp932。store の first_unrepresentable に ShiftJis を渡して BMP の表を作り、BMP 外は ADR 0015 のとおり対象外。表を使う規則がなければ作らない。窓に閉じた OnceCell と Arc で8 KiB のビット列を共有。規則ファイルも同じ表を使い、符号化器が無いときは受け付けない。復号で字が変わる注意は従来の出力確認で扱う。
- Linux release の core / application / store の rlib を rustc -O の一時比較器で使用。全1,112,064スカラーを1字ずつ first_outside と encoded(ShiftJis) で検査し、可7,521、不可1,104,543、不一致0。初案は毎回表を作り、並行ビルド時21回の中央値20.2 ms。再利用導入後にも全数一致。再計測で表のみ21回の中央値9.361 ms。同じ窓の2列（cp932、required cp932）の解析初回9.182 ms、再利用1万回平均325 ns。行の走査を含まず、異なるビルド負荷の中央値同士では比較しない。
- Clippy の直接添字・型引数と Debug を修正。cargo test --locked（core、application、store の lib と nene-ledger の bin、column_check wording cell_rules check_file cp932）は Linux・Windows GNU 各41件成功。cp932_is_lazy_and_shared_only_by_the_supplied_instance、check_files_cp932_survives_sharing、column_check_cp932_uses_the_saving_encoder_and_jumps_to_bad_text。4パッケージ clippy、make conformance（788ファイル）、git diff --check 成功。
- Windows 実画面で5行中「東京😀」「𠮷」「é」を抽出し「髙﨑¥ﾊﾟ」と空欄は通過。1列目へ戻し :faults で元3行目・2列目・U+1F600、Enter で2列目に移動。CSV は cmp 一致。

## 421. 選択範囲と列の集計パレット（#1254、STAT-09、ADR 0022）

- :calc は既存の集計の SUM、AVERAGE（小数6桁）、COUNT、COUNTA、COUNTBLANK、MIN、MAX を表示し、Ctrl+C で値だけを渡す。集計中・未確定・あふれの値を渡さない。範囲・列の対象と数でない件数を表示。/design は権限設定のみ。通常相談の対象と件数の案を採用。
- 初回にコピー処理の長さ・複雑さ、可変参照と試験の範囲指定を修正。cargo test --locked --lib --bin nene-ledger -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- calculation encoding_candidate column_check_recall totals selection_stats wording は Linux と Windows GNU 各51件成功。calculation_palette_follows_the_column_scope_and_copies_only_the_value で表示行660、平均330、全行1660、非数値1。空欄・欠落・桁あふれと別のコピー操作も検証。3パッケージ clippy と make conformance（789ファイル）成功。
- X11 仮想画面で360、1000、300、text、空文字の範囲は合計1660、平均553.333333、数3・非空4・空1・非数1、最小300・最大1000。下キーと Ctrl+C で平均を選び、貼り戻した文字列が数値だけであることを確認。別セルに貼り付けて Ctrl+Z で e に復元。原本 cmp 一致。

## 422. 大きな分数の整数桁の丸め（#1257、ADR 0046、STAT-09）

- #1256 の調査で発見。−i128::MAX / 3 を −38 桁で四捨五入する試験で期待 −10^38 に対し 0 を再現。分母 × 10^38 が収まらず、値より十分遠い桁と同じ扱いになっていた。負の桁は整数部を先に求め、半分（10 の正の冪の半分は必ず整数）との比較と剰余で判定する。
- cargo test --locked -p nene-ledger-core --lib -- ratio:: formula_eval round は Linux・Windows GNU 各20件成功（広い名前一致で roundtrip 等を含み、ratio 自体は各8件）。rounding_integer_places_keeps_the_half_when_denominator_would_overflow が正負・分母3と7の回帰試験。core clippy、git diff --check 成功。
- core の rlib にリンクした比較器に Python 多倍長整数の divmod(|n|, d × 10^k) を使った正答を渡す。seed 1257、k は1〜40、各500組の分子と正分母、正負双方、3方式の計120,000件すべて一致。表現範囲外の期待値は None。

## 423. パレットで合計と平均を丸める（#1256、STAT-09）

- F1 :calc sum 2 / :calc average -1。指定は−38〜10。SelectionStats の合計と数の個数から Ratio を作り、ROUND・ROUNDDOWN・ROUNDUP は既存の丸め（負の桁は §422）を使う。平均の6桁表示を入力に使わず、途中の指定・範囲外・あふれはコピー不可。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-application -p nene-ledger -- calculation totals selection_stats command_palette は Linux・Windows GNU 各92件成功。calculation_rounds_before_display_precision_and_preserves_sign で −1.2349999 の6桁表示 −1.235 に対し2桁の四捨五入は −1.23。2パッケージ clippy、make conformance、git diff --check 成功。
- X11 仮想画面で −125、−165、空欄2、非数1を選択。平均 −145 を十の位まで丸め、順に −150、−140、−150 を表示。2件目を Ctrl+C でコピーし貼り戻した文字列は −140。CSV は cmp 一致。

## 424. 明示的な中央値と原文の種類数（#1260、STAT-09）

- :calc more を確定すると範囲集計と同じ対象を数え直す。表示中・再読込・背景処理とも同じ集計器を使い、数値は一度だけ読む。通常は追加の値を保持しない。背景処理は同じ RangeJob 内で選択順位を確定し、終了前後の取消を確認。上限を超えた結果を概算に替えない。
- 初回の入れ子・可視性・複雑さ・文書の指摘を修正。未保存の変更を試験に加えた際に全行の期待値が旧値3.5のままで失敗。編集後の1・6・8・9に合わせ7に修正。cargo test --locked --lib --bin nene-ledger（core、scan、application、app、calculation totals selection_stats selection_accumulator range_job wording）は Linux・Windows GNU 各53件成功。Linux scan --test folding -- job_ の完了・中止3件、4パッケージ clippy、make conformance（790ファイル）成功。
- calculation_more_tracks_visible_and_all_rows_and_their_edits で編集後の表示行は中央値5・2種類、全行は7・5種類。selection_accumulator_median_and_distinct_have_independent_limits は10,001種類で中央値5000を維持、1,048,577個の同値で種類数1を維持。X11 で360、1000、300、text、空欄から中央値360と4種類、非数1を表示し Ctrl+C と貼り戻しで4を確認。原本 cmp 一致。

## 425. 列変換の作用と影響判定（GitHub #1262）

- FR-003・011 / ADR 0005。Transform::change で値に変化のない場合は None。Trim は検査規則と同じ str::trim、CompactSpaces は半角スペースの連続だけを詰める。先頭だけの指定で後続は大小を保つ。画面・保存への接続前のため XFRM-01〜03 の状態は据え置き。
- cargo test --locked --lib -p nene-ledger-core -- transform を Linux と Windows（--target x86_64-pc-windows-gnu）で各3件成功。空・先頭ゼロ・和文・ß の展開・トルコ語の İ・ギリシャ語の語末シグマ・改行・NBSP を検証。cargo clippy --locked -p nene-ledger-core --all-targets --no-deps、make conformance（791ファイル）成功。

## 426. 列変換のプレビュー（GitHub #1264）

- F1 :transform 2 upper 等。指定列のみを裏で走査。未保存の差分を重ね、見出しを除き非表示行を含む。表示順には適用しない。Claude CLI の /design はアクセス管理用のため権限変更せず通常相談。件数と前後の例を分け、最初の差を中心に各18文字まで、制御文字をエスケープ。適用機能は後続。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- transform_preview row_query wording。Linux と Windows（--target x86_64-pc-windows-gnu）各51件成功。絞り込みで隠れた2行だけが変化（編集 x を含む）、1万文字後の空白、10003件、対象外の指定を検証。初回の可視性混在と分岐の複雑度、分割位置の誤り、公開欄の説明不足を修正し再検証。同じ3パッケージで cargo clippy --locked --all-targets --no-deps、make conformance（792ファイル）、git diff --check 成功。
- Xvfb 1024×640、5行の2列目 a〜e に upper で5 / 5 と a → A、Esc 後 trim で0 / 5 と例なし。元のCSVを cmp で照合。

## 427. 原本と差分に列規則を重ねる（GitHub #1266）

- ADR 0005・0024。CellEdits に列の同一性ごとの規則だけを持ち、原本と編集を解決してから順に作用させる。見出しは規則ごとに原本の範囲を保持し、追加行は原本と区別する。最終結果が一致すれば変更なし。適用操作と保存は後続。
- cargo test --locked --lib -p nene-ledger-core -- transform cell_edits を Linux と Windows（--target x86_64-pc-windows-gnu）で各7件成功。追加列・追加行・欠落・未保存の編集・2行の見出し・相殺・逆順の取り消し・異なる規則の取り消し拒否を検証。行番号1億は疎な参照1件で、全行の走査計測ではない。cargo clippy --locked -p nene-ledger-core --all-targets --no-deps、make conformance（793ファイル）成功。

## 428. 列変換を照合・書き出しと追加行の通常保存で共有（GitHub #1268）

- 列順変更・原本・未保存編集・追加行・欠落・見出しを組み合わせて出力、変換後の値に対する文字コード検査、指定列のみの visit_rows を照合。最初の検査位置は初回に1始まりを期待し失敗、ExportFindings::first の契約どおり0始まりにテストを修正。追加行の ß,a は引用付き SS,A、最終改行なしを維持。原本行の通常保存と適用 UI は後続。
- cargo test --locked --lib -p nene-ledger-core -p nene-ledger-application -- transform cell_edits record_columns export_planning save_planning が Linux・Windows（--target x86_64-pc-windows-gnu）で各78件成功。続いてテストのみを追加・拡張し -- transform_added_row column_transform_reaches で両 OS 各2件成功。同じ2パッケージで cargo clippy --locked --all-targets --no-deps、make conformance（793ファイル）、git diff --check 成功。

## 429. 通常保存の原本行にも列規則を反映（GitHub #1270）

- 列規則が残る場合だけ既存の分割読みに入り、対象の原文または編集値で変換を評価。見出しと対象外のバイトは復号せず、対象が不正なときは Unwritable。変換結果は行単位。通常の行の組み立てを共有。BOM・引用・改行混在・末尾改行なし・列挿入・単独空セル・Shift_JIS の実ファイルまで確認。画面での適用と変換後の符号化の事前検査は後続。
- 初回59件成功後、添字と入れ子の静的検査を修正。行移動＋大文字化の追加試験で CR の直後へ移動した空行の LF が結合し行が消えた。既存の空行保護を共有し、A CR 空の引用セル LF B LF を確認。Plain・Backslash は引き続き引用できない。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- transform_source save_planning scan_lookup column_transform cell_edits を Linux と Windows（--target x86_64-pc-windows-gnu）で各60件成功。同3パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（793ファイル）、git diff --check 成功。

## 430. 列変換後の保存の符号化検査（GitHub #1272）

- 保存の問題一覧と列変換時の書込み前検査に visit_written を使う。変更のない原本は除き、編集値は原本と重ねて数えない。Shift_JIS で ß → SS が通り、円記号の往復注意は確認後に通り、絵文字は確認済みでも拒否。Windows-1252 原文の µ → Μ（ギリシャ大文字）を表現不能として検出。セルの欠落・追加・削除・取消も確認。適用 UI は後続。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- visit_written save_planning encoding_inspection save_roundtrip が Linux と Windows（--target x86_64-pc-windows-gnu）で各72件成功。初回の引数の型、入れ子、テスト内の変数名の重複を修正。同3パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（793ファイル）、git diff --check 成功。

## 431. 列変換の Undo / Redo（GitHub #1274）

- EditStep::Transform で規則のみを履歴に積み、既存の revision を進める。セル編集→規則→取り消し2回→やり直し2回、別編集でのやり直し破棄を検証。全行の変換前の値は保持しない。規則が残ったまま保存に成功すると旧原本の履歴を消去。規則を取り消して保存した場合は従来の編集履歴・やり直しを保持。適用の画面は後続。
- cargo test --locked --lib -p nene-ledger-application -- transform_history edit_history undo_still_works_after_saving drops_the_history を Linux・Windows（--target x86_64-pc-windows-gnu）で各10件成功。初回は入力の確定操作不足で2件失敗しテストを修正。関数の行数と変数名を修正し cargo clippy --locked -p nene-ledger-application --all-targets --no-deps、make conformance（793ファイル）、git diff --check 成功。

## 432. 表、詳細、セルの検査と列変換（GitHub #1276）

- 表と詳細ペイン、検査の破線・違反一覧で CellEdits::shown_edit を共有。未読の原本には変換をかけず、表示用のタブ記号に置き換える前の原文を使う。タブと空白を含むセルが trim 後に表も詳細も abc となり、検査が修正済みになり、Undo で元の値と違反一覧が戻ることを確認。適用操作は後続。
- cargo test --locked --lib -p nene-ledger-core -p nene-ledger-application -- transform_display column_check edited_cells detail_content detail_pane frame_painter cell_edits、Linux と Windows（--target x86_64-pc-windows-gnu）で各43件成功。同2パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（793ファイル）、git diff --check 成功。

## 433. コピーと選択集計に列変換を反映（GitHub #1278）

- CellEdits::effective を TSV と HTML の上限付きコピー、画面と再読込、背景の選択集計で使用。編集した全角空白と原本の半角空白を trim した後は空欄2件・非空1件・数1件。初回の期待値で cells に空欄を含めて失敗し、定義を確認して修正。HTML の値属性と TSV、Undo 後の空白も検証。適用 UI は後続。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-application -p nene-ledger -- transform_copy totals copy clipboard_html tsv を Linux と Windows（--target x86_64-pc-windows-gnu）で各65件成功。同2パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（793ファイル）、git diff --check 成功。

## 434. 列変換後の検索と置換（GitHub #1280）

- 原本に連続空白があり表示だけが一致する例を固定。列変換下で原本の ASCII だけによる候補除外を止める。単一と一括の置換判定を共有し、列規則で結果が同じなら除く。内訳は変換後、履歴は変換前。大文字化した列で b1 を xyz に置換し B1 → XYZ の内訳、2回の Undo で差分なし。列規則があるときだけ内訳の対を一時保持する。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-application -p nene-ledger -- find_scope replace_breakdown replace_completion replacing_ replace_fold finding_ を Linux と Windows（--target x86_64-pc-windows-gnu）で各39件成功。初回の複雑度を内訳準備の分離で修正。同2パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（793ファイル）、git diff --check 成功。

## 435. 派生列の入力に列変換を反映（GitHub #1282）

- 列の複製、分割の見本と実行、結合、行複製、式の見本・書込み・式の一括評価に変換結果を渡す。式は参照した列で変化した文字列だけを行単位で保持。タブを含む単価を trim 後に数量と掛け、見本と実行で 12 × 3 = 36。a b を大文字化して複製 A B、分割の先頭 A、結合 A B-東京。適用操作は後続。
- cargo test --locked --lib -p nene-ledger-application -- formula_ duplicating_ duplicate_columns splitting_ split_ joining_ join_columns transform_inputs は Linux と Windows（--target x86_64-pc-windows-gnu）各57件成功。既存55件を確認後、評価時の入れ子を整理し2件追加。cargo clippy --locked -p nene-ledger-application --all-targets --no-deps、make conformance（793ファイル）、git diff --check 成功。

## 436. 確認後の列変換を有効化（GitHub #1284）

- F1 :transform 2 upper。非表示行を含み見出しを除く。Enter で影響件数と最初の例、再度 Enter で適用。Esc、0件、読取専用、確認後の編集では適用しない。今後の編集にも作用し、適用したまま保存すると履歴を破棄。6言語で表示。Claude CLI /design はアクセス設定のみのため権限変更なしで通常相談し、警告と操作の行を分離。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- transform_ wording saved_roundtrip を Linux と Windows（--target x86_64-pc-windows-gnu）で各36件。テスト追加後 -- transform_case_and_spaces で各1件（upper・first・lower・compact・trim の実ファイル確認）。保存前は原本不変、Undo・Redo 後の保存も BOM、混在改行、引用と末尾改行なしを維持。初回の関数長・テスト複雑度と英語文言の置換ミスを修正。同3パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（793ファイル）、git diff --check 成功。
- cargo build --locked -p nene-ledger を両 OS 向けに実行。Xvfb 1024×640 で a〜e の 5 / 5、適用→Ctrl+Z・Ctrl+Y・Ctrl+S 後の CSV が期待値と cmp 一致。Windows の日本語画面（winui.ps1、1100×660）で 3 / 5、straße → STRASSE、後続入力と保存時の案内、適用後に変わった3セルだけが緑の印。未保存で元 CSV は cmp 一致。XFRM-01・02 を確認済み（第1段階85 / 124）。XFRM-03 は見えない文字の除去が残る。

## 437. 印を出す文字の個別除去（GitHub #1286）

- F1 :transform 2 remove U+200B。表で印に置き換える文字（cell_display::mark_of）のみ、16進4桁で1種類ずつ指定。無効・可視・複数指定は拒否。実ファイルで2か所のゼロ幅空白を除き、ファイルの BOM、見出しにある同じ字、絵文字の結合子・NBSP・セル内の U+FEFF・タブを維持。XFRM-03 を確認済みに更新（86 / 124）。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- transform_ cell_display が Linux・Windows（--target x86_64-pc-windows-gnu）各33件成功。同3パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（793ファイル）、git diff --check 成功。

## 438. 明示した読み順で日付を書き直す（GitHub #1287）

- F1 :transform 2 date dmy iso。ymd / dmy / mdy を明示し既存の日付解析で受理する。出力は iso / slash / compact / jp。時刻・前後空白は保持。Claude CLI /design は権限設定のみのため権限は変えず通常相談し、解釈できない件数と変更しない旨を6言語で表示。空文字・欠落は未解釈の件数から除く。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- transform_ date_reading date_style date_summary wording を Linux と Windows（--target x86_64-pc-windows-gnu）各42件成功。同3パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（794ファイル）、git diff --check 成功。
- Xvfb で6行中変更2件・読めない1件、2025-02-29 は保持、2024.2.29T0:05 の時刻は不変。続いて Python random.Random(1287) で年1800〜2400・月1〜13・日1〜32、区切り3種・時刻有無・前後空白・BOM・引用・混在改行の5万行を生成。datetime.date の期待値は変換43812件・未解釈6188件、実画面と一致。適用→Undo→Redo→保存の結果を cmp で照合し SHA-256 は双方 9dab4e60c7d9bdee37d01a2d45310c11e146beca73a2f9f4de627886157adc52。XFRM-05 を確認済みに更新。

## 439. 列規則のための置換結果上限（#1290、XFRM-04）

- FindQuery::replaced_with_limit で前後の原文・置換文字列・捕捉参照を UTF-8 バイトで数え、超過時は部分結果を捨てる。捕捉は転記前に検査。正規表現のリテラル部は interpolate が一回分を追加後に検査するので、式自体の大きさは別途制限する。通常の置換の上限は従来どおり。
- cargo test --locked --lib -p nene-ledger-core -- find_query は Linux と Windows GNU 実機で各36件成功。前xx後を展開した10バイトと0〜9の各制限、リテラル超過、空への置換を確認。初回 Clippy の深さと行数の指摘で展開を分離後、同じ Linux テスト、同パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（794ファイル）、git diff --check 成功。

## 440. 列置換の規則と行複製（#1292、XFRM-04）

- FindQuery と置換式を Arc で共有。置換結果は 1 MiB まで、超過時に元値を維持しプレビュー用のフラグを返す。行複製では同じ列規則を二度適用しないよう差分までをコピー。Undo 時は参照で照合。
- cargo check --tests で所有権移動を検出し確認を参照比較へ。初回の複製試験は画面未初期化で Stay。追加行の ID を追跡し、カーソル操作で画面を初期化してから 0012 → 000012、Undo 2回で未保存なし、Redo 2回後の値を検証。捕捉512 KiBの2回展開と末尾1バイト超過も確認。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- transform duplicating_rows は Linux / Windows GNU 各37件成功。Clippy の値渡しと冗長なクロージャを修正し、後者は該当試験のみ Linux 再実行。3パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（794ファイル）成功。

## 441. 文字列・正規表現の列置換（#1294、XFRM-04）

- :transform 2 replace old,new と regex x([0-9]+),ID-$1。入力は CSV 1行2項目で4096バイト以内。大小・幅を区別、空検索は拒否、空一致は対象外。/design は同意管理の案内のみ。通常の助言から超過件数を表示して列全体の確定を拒否する案を採用し、後から変更して超過した場合の当該規則のスキップを6言語で明示。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- transform wording は Linux と Windows GNU 各44件成功。引用符・カンマ・空への置換、混在時の全件拒否、後方参照と文字列置換を重ねて保存し見出し・欠落・大文字が不変。Clippy の文書と数値型指摘で MiB の表記を直し先頭3項目の二重解析を解消後、Linux の transform_preview transform_replace 6件を再実行、同3パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（794ファイル）、git diff --check 成功。
- cargo build --locked -p nene-ledger、Xvfb 1024×640 で F1 → regex 入力 → Enter、2/5 と最初の差・上限案内を確認。確定、Undo、Redo、保存後 x12 → ID-12、x0007 → ID-0007、X24 と x と欠落は不変。cmp 一致。

## 442. 重複候補を保存順で抽出（#1296、XFRM-09）

- :duplicates first 1 2 / last はキー1〜32列を指定。組ごとに保存位置最小・最大の1件を残し、他の位置を抽出。照合は各列の長さと UTF-8 バイト、欠落は空欄と区別。保持キーを既存の128 MiB 予算から容量+128バイトずつ見積もり、結果位置と合計。last は以前の位置が後から出るため単調増加を前提とする圧縮を避け、既存の位置整列を利用。
- cargo test --locked --lib -p nene-ledger-application -- row_query は Linux と Windows GNU 各30件成功。列の切れ目、欠落と空、入力列順、同じ組3件、不正指定、予算150バイトの打ち切り。Clippy の認知複雑度と桁区切り指摘を受け通常句の解析を分け Linux の同範囲再実行、cargo clippy --locked -p nene-ledger-application --all-targets --no-deps と make conformance（795ファイル）成功。削除の対象とする接続は次段。

## 443. 重複の確認と削除（#1298、XFRM-09）

- :duplicates first / last で残す側を指定し、候補を確認後 :delete-filtered で件数を再入力。/design は同意管理のみ、通常の助言を基に残す側から書く案内を6言語で追加。抽出時の編集履歴を QueryResults に保持、編集後は再抽出が必要。手動非表示もキーの照合対象、削除は表示分だけ。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- duplicates filtered_deletion delete_filtered wording は Linux / Windows GNU 各22件成功。初回の試験で非公開の件数取得を使いコンパイルできず、表示行数で検証。両モードの複合キー・誤った件数・Undo・Redo・原本維持と保存、編集後の再抽出。Clippy の行数と公開範囲の指摘でスペイン語文言を短縮、抽出時点の判定を結果側へ集約し Linux の関連12件再実行。3パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（795ファイル）、git diff --check 成功。
- cargo build --locked -p nene-ledger、Xvfb 1024×640。Python Random(1298) で10万行、番号・0〜7999・空/0/000/カンマ入り/東京/X/x の3列、UTF-8 BOM と混在改行、最終改行なし。:duplicates last 2 3 で削除確認53408件、再入力して保存。Python の組ごとの最後の行を保存順に残した46592行と cmp 一致、SHA-256 e7cd0877de507cb833cf2a94388230c61077da2406ddde0b06bb22962f4a648f。

## 444. 幅対応を検索と共有（#1300、XFRM-07 の一部）

- character_width に検索の対応表・カナの合成・全角 ASCII と空白の変換を移動。Wide と Narrow で利用。ひらがな・丸数字・㍿・漢字・絵文字は保持。対象は検索で扱ってきた範囲。互換正規化は含まない。
- cargo test --locked --lib -p nene-ledger-core -- find_query find_folding character_width transform は Linux / Windows GNU 各49件成功。ASCII 印字文字95と半角カナ域63について単独・濁点付き・半濁点付きの474通りで全角化後の再実行と半角への往復を確認。cargo clippy --locked -p nene-ledger-core --all-targets --no-deps、make conformance（796ファイル）、git diff --check 成功。

## 445. 列に wide と narrow を指定（#1302、XFRM-07 の一部）

- F1 :transform 2 wide と narrow。対象以外と見出しを保持。transform_width_quotes_new_csv_delimiters_and_preserves_other_bytes で全角のカンマ・引用符から CSV の区切り・引用符に変わる場合の引用、ガとパの分解・逆変換、① の保持、混在改行と BOM・欠落・最終改行なしを保存結果で確認。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-application -p nene-ledger -- transform、Linux と Windows GNU 各29件成功。同2パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（796ファイル）、git diff --check 成功。NFKC を含まないため項目全体の確認済み化は保留。

## 446. NFKC の採否に向けた独立試験（#1304、XFRM-07）

- [ADR 0047（提案）](../adr/0047-nfkc.md) に入力、適合試験の作り方、5回の中央値と初回の失敗・修正を記載。試験用パッケージで cargo run --release --locked、cargo build --release --locked --target x86_64-pc-windows-gnu と実行、cargo tree -e features、cargo deny --locked check。両 OS で100855件一致、対象外1094910スカラー不変。no_std と alloc の入出力上限付き試作も公式データに一致。
- 提案のみ。製品の依存・許可・ゲート・スキーマ・動作は変更せず。git diff --check と索引の相対リンクを確認。

## 447. 検査規則に列の位置と見出し名を追加（#1306、VALD-02）

- :check 1 name=id; check 2 name="Unit Price" num。指定した各列の非空の見出しを上から「 / 」で結び、編集済みの値と元データを照合。切断時は拒否。違う場合は現在の結果を保ち走査しない。/design は同意管理のみ、通常の提案の列番号・期待名・実名の順を取り入れ、期待名と実名は6言語の別行とした。規則ファイルは同じ版の field 内、従来版では未知の規則となる。
- cargo check --locked --tests、cargo test --locked --lib --bin nene-ledger -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- column_check check_file transform_preview wording で Linux 初回40件。Clippy の名前の重なり・初期化順・行数を修正、列検査とファイル25件、準備処理をパレットに集めた後は column_check check_file column_names row_query の66件、Windows GNU は当初の範囲40件成功。規則の保存・再読、誤った順序の拒否、再検査を確認。
- column_check_header_raw_multirow_and_cut を両 OS 各1件追加実行。複数見出し、改行の表示記号と原値の区別、切断を確認。3パッケージの cargo clippy --locked --all-targets --no-deps、追加後の application の同検査、make conformance（797ファイル）、git diff --check 成功。

## 448. 一意性の判定と理由（#1308、VALD-02 の一部）

- RepeatedValues に空欄・欠落を除く非加工の文字列を保持。初出だけ UTF-8 バイト数+128を見積もり、保持できない場合は挿入前に拒否。CellRules の判定と6言語の理由を追加。走査とコマンドの接続は次段。
- cargo test --locked --lib -p nene-ledger-core -p nene-ledger-application -- repeated_values cell_rules column_check wording、Linux / Windows GNU 各22件成功。大小・幅・先頭ゼロ・必須との組合せ、131バイトでの拒否を確認。CNF-001 の指摘で derive Default を外し empty に限定。Linux の対象2件再実行、同2パッケージの cargo clippy --locked --all-targets --no-deps と make conformance（798ファイル）成功。

## 449. unique を保存・共有・再検査（#1310、VALD-02）

- :check 1 name=id required unique。空欄と欠落は required だけで検査。指定列を全データ行で先行集計、絞り込み前に出現数2以上の値を特定し初出を含めて抽出。進捗は両走査の合計。編集後は当該規則の判定を保留し、絞り込み併用時も古い結果での削除を拒否。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- column_check check_file row_query duplicates encoding_snapshot transform_preview は Linux と Windows GNU 各84件成功。古い候補の削除防止を追加後 column_check_unique filtered_deletion duplicates 各12件、同3パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（798ファイル）、git diff --check 成功。
- cargo build --locked -p nene-ledger。Xvfb 1024×640、§443 の生成法で乱数種1310、2列目は番号と3列目の文字列をカンマで結び引用。:check 2 name=key unique; filter 1 num >= 23000 による違反印と64253行の確認表示を検査用 CSV で確認。件数再入力後に保存、Python Counter で全体のキーを数えて対象を除いた35747行と cmp 一致（SHA-256 a6b0ab2e7be70d085d905823f841ce1917ac5f14286ebdbc531ea7bb3a40874c）。

## 450. テンプレートによる列選択（#1312、XFRM-16）

- 検査の選択肢と CSV 1行の分割処理を共有。1 MiB、1万項目、各4096バイトまで。見出しを文字列として照合し、指定の反復・不足・曖昧・未準備を拒否。列全体選択は表示移動と共有し、他列は既存の表示順。未保存の変更にはしない。
- cargo test --locked --lib -p nene-ledger-application -- column_template column_values column_check move_columns shift_columns dragging_columns、Linux / Windows GNU 各12件成功。引用されたカンマ、幅違い、複数段、事前の入替、失敗時の選択維持、書き出し列順を確認。同パッケージの cargo clippy --locked --all-targets --no-deps と make conformance（799ファイル）、git diff --check 成功。

## 451. テンプレートから選択範囲の書き出しへ（#1314、XFRM-16）

- F1 :template code,id。該当する列を左に集め、表示中の行を見出し付きで出す設定を開く。通常の書き出しと同じく範囲や形式を確認してから別ファイルへ。初回のデザイン相談は引用符を直して再実行。/design は同意管理のみ。通常の提案を踏まえて列順と書き出しの案内、指定位置付きのエラーを6言語に追加。
- cargo test --locked --lib --bin nene-ledger -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- column_template selected_export export_format wording、Linux と Windows GNU 各18件成功。名前が足りない場合に画面を維持、絞り込み・降順を保ち code,id の順で003,3と002,2を出力、原本不変。Clippy のテスト変数の重なり・類似指摘を直し該当1件再実行。3パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（799ファイル）、git diff --check 成功。
- cargo build --locked -p nene-ledger。Xvfb 1024×640 で id,skip,code の3列に適用、初期範囲4×2・見出し込みと UTF-8、LF を確認。Esc で code,id の選択が残り skip は右端。原本 cmp 一致。

## 452. 出典付きの規則ファイル（#1316、VALD-05）

- ADR 0008 の版更新条件に従って ADR 0048 を追加。第2版だけ verified と source を要求。/design は同意管理のみ、通常の案内案から実行注意の下に確認日・出典を置き、URL が読めるよう行を分けた。通信なし。第1版にメタデータを許さず、利用者が規則を新規保存するときは検査部分だけを書き出す。
- cargo check -p nene-ledger --tests --locked、cargo test --locked --lib --bin nene-ledger -p nene-ledger-core -p nene-ledger-application -p nene-ledger -- check_file wording は Linux / Windows GNU 各21件成功。閏日・CRLF・片方欠落・不正な日付・制御文字・ユーザー情報付き URL・未知版・旧版の維持と未実行の確認画面を検証。同3パッケージの cargo clippy --locked --all-targets --no-deps、make conformance（801ファイル）、git diff --check 成功。

## 453. 外部規則の初期セット（#1318、VALD-05）

- [確認日と対象範囲](../../packaging/checks/README.md)。弥生会計の通常仕訳の項目仕様、Shopify の説明と公式 CSV を参照。後者はサンプルの列順で検査。楽天市場は検索で公開の一次仕様を確定できず規則を作成していない。
- cargo test --locked --bin nene-ledger -p nene-ledger -- preset_、Linux と Windows GNU 各3件成功。Windows 専用試験の作業場所に依存しないよう、テスト専用に同じファイルを一時配置して再読。修正後 Linux 同3件と bash tools/windows-tests.sh preset_（app 3件・application 1件）成功。製品実行ファイルへ規則を埋め込まない。
- 合成4行ずつ。通常仕訳は伝票・小数・摘要幅超過の3行、顧客は配信同意の on だけ1行を検出し原本不変。cargo clippy --locked -p nene-ledger --all-targets --no-deps と make conformance（801ファイル）成功。実サービスへの送信なし。

## 454. #1320 同梱規則を選ぶ（VALD-05、ARC-007、QLT-013、ADR 0048）

- Claude の /design は同意管理のみ。直接相談の頭文字案は2件のため保留し、既存の上下選択を使用。:preset + Enter で実行ファイル隣の checks を列挙。全128項目まで、英小文字・数字・ハイフン1〜64文字 + .checks.txt の通常ファイルを名前順に表示。選択時も再列挙して名前で照合。欠落時は失敗。同名ファイルの内容変更は検出しない。読み込み以降は :open-checks と同じ。6言語。
- cargo test --locked --lib --bin nene-ledger（core/application/app、preset_ check_file wording）Linux と Windows GNU 各24件成功。clippy は未使用引数の型と借用を修正、Linux 成功。make conformance 802件成功。
- Xvfb 1024×640 で2行目の弥生を選択。出典末尾が 1854 までしか見えず、38文字ごとに折り返して 18545 まで再確認。Windows 実機 winui.ps1 1100×660 は Shopify の確認日と URL 全体、未適用から Esc、元 CSV の cmp 一致。狭い画面では見切れる可能性あり。パッケージへの組込みは別途。

## 455. #1322 規則ファイルの同梱（VALD-05、FR-027、QLT-013）

- 7215852 の git archive を独立展開し変更を適用。bash tools/dist.sh と bash tools/msix.sh（notices-check、build-windows、Windows SDK）成功。ZIP SHA-256 6b78c7159f8fdcf37860d7e93e5ad251bc3b0796f0552aa289a6a9c328ea6cdd、未署名 MSIX d43a4655c6210d95e13c00f54a58a54565d7fb9f5af6d4de01014efddb284ace。試作後に dist.sh 冒頭のコメントのみ補足。
- Python zipfile.testzip と namelist / read で実行ファイルが1件、同じ階層の checks/README.md と両 *.checks.txt が各1件、実行ファイル・規則・説明書が原本と全バイト一致。ZIP を別に展開し Windows 実機で :preset → 2候補 → Shopify 確認日と出典 → Esc、元表 cmp 一致。MSIX は内容まで。署名・設置・公開なし。
- 例示のうち弥生通常仕訳と Shopify 顧客の一部を収録。対象範囲は同梱説明を参照。楽天は未収録。機能台帳225 ID 一意、フェーズ1有効124件のうち確認済み92件。

## 456. #1324 種類数の概算（STAT-08、FR-012、ADR 0007、QLT-014）

- 要約のみ。保持上限の瞬間に頻度表の全キーと上限を超えた値から開始。空欄・欠落は除外し、既知の非空種類数以上、非空行数以下。件数・重複の確定値とは別。選択用の一覧に概算を使わない。表示は次。
- [Flajolet ほか](https://algo.inria.fr/flajolet/Publications/FlFuGaMe07.pdf) の HyperLogLog を参考に64ビット、2^14 個の 1 B レジスタ、FNV-1a 後に混合。小数域は空きの減少ごとの期待試行回数を固定小数点で加算。最初の clippy 指摘は入れ子の切り出し・可視性・型・テスト整理で解消。cargo test --locked --lib -p nene-ledger-application -- column_summary cardinality は Linux・Windows 各11件、clippy と make conformance 803件成功。
- Linux rustc -O で集計器単体（上下限制約前）。1からの十進、台帳-8桁、9849575243234327431倍の下位64ビット16進16桁、十進/A、東京都9桁番地。各 10001・40000・41000・50000・100000・1000000件、絶対相対誤差最大 3.26% → 2.01%。最終100万件の推定は 994579 / 995189 / 998466 / 990678 / 1020142。
- 前4系列と東京都{4〜49}-9桁番地の計50系列×25000〜100000の1000刻み、各3800点。切替をレジスタ数の2.5 / 3 / 3.5 / 4倍で比較し平均絶対誤差率 0.890 / 0.750 / 0.733 / 0.746%、95百分位 2.307 / 1.842 / 1.810 / 1.835%。3.5倍採用。最大3.232%は当該試験内、一般の上限保証なし。

## 457. #1326 種類数の概算表示（STAT-08、FR-012、ADR 0007）

- Claude /design は同意管理のみ。直接相談した案から、種類に概算の明記、重複・頻度には上限による制限の表示を採用。保持上限は3条件なので一律の数を出さない。6言語、README 更新。
- cargo test --locked --lib --bin nene-ledger（app/application/core、column_summary column_menu wording）Linux と Windows 各36件成功。column_summary_estimate_is_labelled_and_cannot_filter で4097バイトの値と重複・空欄、概算2と抽出不可。スペイン語の文言を短縮し clippy と make conformance 803件成功。
- Xvfb 1024×640、seq 1 100000。最初は列幅の違いでセルへ移動したため列の矢印位置を修正。Estimated distinct values 100,000（単体100316を非空件数で制限）、重複と頻度の警告。概算行で Enter を押しても要約のまま。分位点の概算は別途。

## 458. #1328 四分位点の概算器（STAT-08、FR-012、ADR 0007、RS-003）

- [Dunning のスケール不変条件](https://arxiv.org/abs/1903.09919) を参考に線形スケール、1群は max(1, floor(N/1024)) 件以下。8192群で整列・併合。合計や重み付きの積の桁あふれ、平均の丸めで区間外なら中止。十進のまま各半分の中央順位を含む重心を選択。小数6桁に平均を丸める。Clippy の入れ子と CNF-001 の Default を修正。
- Linux release の単体、i=0〜1999999、i×step mod 2000000、step=1 / 1999999 / 999983 / 29831 / 65537。Q1・中央値・Q3 の正解 499999.5 / 999999.5 / 1499999.5 に対し最大差845.339未満（全体の0.0423%未満）。試験上の値で保証なし。
- 同じ各値を100万で整数除算して10000倍。初版は中央値224.49〜9912.69と大きく外れた。併合時に重心の値が1024種類以下なら同値群を分けて扱い、中央2順位の中点を使うよう修正。5通りすべて 0 / 5000 / 10000、連番の結果不変。複雑な分布では依然誤差あり。
- cargo test --locked --lib -p nene-ledger-core -- quantile_digest Linux・Windows 各3件成功、clippy と make conformance 804件成功。選択範囲の計算には使わない。

## 459. #1330 列専用の分位点の概算（STAT-08、FR-012、ADR 0007・0022）

- 1048577件目の数値で保持値とその数値から概算を開始。正確な値と別欄に保ち、分布は出さない。桁あふれ・範囲外なら概算は出さない。選択範囲の計算と貼り付けは従来通り。Claude /design は同意管理のみ、直接相談を基に各行に「概算」を付けて下段で正確な値と分布の上限を案内。6言語。
- cargo test --locked --lib --bin nene-ledger（app/application/core、column_summary summary_menu quartiles selection_accumulator wording）Linux・Windows 各33件、clippy と make conformance 804件成功。正確な値を使う選択範囲側の上限も維持。
- Xvfb 1024×640、release で seq 1 1100000。種類概算1095938、合計605000550000、平均550000.5、概算の中央値549740.5 / Q1 274906.5 / Q3 824843.5（正解との差 −260 / −94 / −157）。末尾に1048576件の上限、分布なし。

## 460. #1332 表示と同値の置換（FIND-01・02、FR-008、ADR 0030）

- 選択範囲と列変換を調査。a→aa の列で a1 が aa1 と見えるとき 1→1 の置換が変更扱いになり、再変換で a が増える。transformed_find_same_replacement_keeps_shown_and_raw_text は修正前に失敗。置換直後に表示文字列との一致を判定し、同じなら再変換せず除外。
- cargo test --locked --lib -p nene-ledger-application -- find_scope replacing_all find_and_replace replace_count、Linux と Windows 各22件成功。範囲外を除外し、全置換の明細なし・Undo 1回で列変換を戻せる。clippy、make conformance 804件成功。異なる文字に置き換えた場合の再変換仕様は維持。手動確認の状態は変えない。

## 461. #1334 Windows のシステムメニュー（WIN-08、FR-025、RS-010、ADR 0013）

- Windows 実機の試験窓のみ、PostMessageW と [GetGUIThreadInfo](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-guithreadinfo)、IsZoomed / IsIconic で確認。WM_NCHITTEST は2。WM_SYSCHAR と WM_SYSKEYDOWN（VK_SPACE、0x20390001）は flags 12。単発の Esc 送信では閉じず、試験では WM_CANCELMODE を使用。X 最大化、R 復元、N 最小化。最小化からは SC_RESTORE で戻して C で終了。閉じるの待ち330msは不安定、530msで確認。
- WM_NCRBUTTONDOWN / UP、UP 単発、WM_CONTEXTMENU、WM_SYSCOMMAND の 0xf090/92/93 と 0xf100（座標指定）は開かず。[既定の処理](https://learn.microsoft.com/en-us/windows/win32/menurc/wm-contextmenu) に任せた場合と WM_CONTEXTMENU だけの対処では右ボタン経路を再現できず。WM_NCRBUTTONUP でも再度タイトルバー内と判定して状態の借用を外し OS メニューを表示。system_menu の Win32 呼び出しに #[expect(unsafe_code)] 1件、SAFETY 併記。
- 右押下・解放、解放だけの両方で flags 20 と所有 HWND 一致。表内の WM_CONTEXTMENU は0。右クリックから X/R/N の順に最大化・復元・最小化を確認。F2 で 1→1Q、右クリック C で未保存確認、Esc で編集保持、元 CSV は cmp 一致。実際の指の操作は未確認。Windows cargo test --lib -p nene-ledger-ui-win32 -- hit_code every_alt_key chrome 2件、clippy（型明記後）、make conformance 804件成功。

## 462. #1336 X11 窓のキー（WIN-08、FR-025、ADR 0013）

- WSLg の xprop -root _NET_SUPPORTED では最大化等はあるが _GTK_SHOW_WINDOW_MENU なし。WM が受け取らなかった Alt+F9 / F10 / F4 を窓ボタンと同じ経路へ。ロック以外の他の修飾キーでは行わない。KeyButMask の否定を u16 に変更、doc の指摘を修正。
- cargo test --locked --lib -p nene-ledger-ui-x11 -- chrome_action key_intent 20件、clippy、make conformance 804件成功。Xvfb 1024×640 で xev -root -event substructure が WM_CHANGE_STATE と _NET_WM_STATE を各1回受信、Ctrl+Alt+F4 で閉じず。1→1q に編集して Alt+F4 で未保存の確認、Esc → Ctrl+Z → Alt+F4 で正常終了、原本 cmp 一致。WM のない環境で要求まで。

## 463. #1338 X11 の窓メニュー（WIN-08、FR-025、QLT-013）

- [GTK の X11 実装](https://github.com/GNOME/gtk/blob/gtk-3-24/gdk/x11/gdkwindow-x11.c) と [Mutter](https://github.com/GNOME/mutter/blob/main/src/x11/window-x11.c) を調査。_NET_SUPPORTED に _GTK_SHOW_WINDOW_MENU があるときだけ要求。コアの入力では機器番号は0。右クリックは画面の座標を送り、Alt+Space は WM に届かなかった場合に窓の左上を使う。WSLg は拡張なし。cargo test --lib -p nene-ledger-ui-x11 -- chrome_action key_intent 20件、clippy、make conformance 804件成功。
- Xvfb 1220×810 で Xlib の検証器が対応の有無を切り替え、非対応0、対応時は窓の右クリック (284,78) と Alt+Space (30,60) の2件だけ、表内は0。Ubuntu 22.04 配布物10点を apt の SHA-256 と照合、一時展開のみで Metacity 3.44 を別の仮想画面・セッションで起動。初回は試験の PID 検索で窓番号が空になり右クリックが外れた。窓位置を確認して (370,75) で再試験、長押しは押下中に表示・解放で終了。通常クリックと Alt+Space はともにメニュー表示。Alt+F10 で縦横最大化→復元、Alt+F9 で Iconic を xprop で確認。
- Windows 実機でも make build-windows の exe を試験し §461 の右クリック相当の入力で最大化、Alt+Space 相当で最大化・復元・最小化・復帰後の終了を再確認。物理操作や全 WM への対応は未確認。

## 464. #1340 Shift_JIS 対応例の照合（JP-01、FR-002、ADR 0015）

- 参照先と9点の詳細は ADR 0015 末尾。JIS0201 / JIS0208 / SHIFTJIS の SHA-256 順に 3f26a4c8c083cb6303dcdfcac2b73e8119c1cc1a7da1736fc7435f6efbd037de / 1c571870457f19c97720631fa83ee491549a96ba1436da1296786a67d8632e87 / 52d6467329db0753c4a658591a3b2b2efdf9bef39ea11d6d1c0c4187917a2368。
- 一時 Rust プローブで encoding_rs の SHIFT_JIS に 0〜255 は単バイト、それ以降65535までは上位から2バイトで入力。置換なしで1文字に復号した9796通りを Python で照合。旧表の7037通り全件が有効、現行の文字を符号化して同じバイトに戻る。残り2759通りは拡張2725・80・制御33。旧表と符号位置の差は9点。815C は両方 U+2015。
- cargo test --locked --lib -p nene-ledger-store -- disputed_positions cp932_extensions Linux・Windows 各2件成功、clippy と make conformance 804件成功。製品の読み書きに変更なし。

## 465. #1342 文字対応とバイト長（JP-01、FR-002、ADR 0015）

- 対応例を §464 の旧 SHIFTJIS.TXT に固定。自動判別の変更なし。CP932 からの差分9点だけを共有し、拡張の除外は既存の ShiftJisExtension。Clippy の複雑度指摘を受けて逆引きと長さの試験を分離。
- cargo test --locked --lib -p nene-ledger-core -- jis_shift shift_jis_extension Linux と Windows 各6件、clippy と make conformance 805件成功。
- Linux release の一時プローブで単バイトと上位非0の2バイトを列挙。制御33点と拡張を除き、復号と差分変換で得た7037件の文字・幅と元バイトへの逆変換が全件一致。逆方向も Unicode の全スカラー（ASCII 制御を除く）を通し、差分変換→encoding_rs→拡張除外で同一の7037組のみ、余分な別名0件。

## 466. #1344 JIS の読み書き（JP-01、FR-002・003、ADR 0015・0049、QLT-008）

- 既存の警告6組と9点の差を共有し、CP932 の既定を維持。設定の v1 と v2 の判別、拡張文字を構造検査で検出。列挙型の分岐漏れと clippy の同じ分岐・真偽値の数を修正。最初の両 OS 各26件の後で構文バイトを見直し、区切りと引用の文字・エスケープを文字単位から解決するよう修正。
- cargo test --locked --lib --bin nene-ledger（core/application/scan/store/app、jis_shift exporting::tests cell_writing row_export reading_file shift_jis_roundtrip decoding_into text_encoding wording）Linux と Windows 各45件、clippy、make conformance 805件成功。拡張と2バイト目を含む5入力の全分割位置。区切り 5C・7E、引用符 5C、QuotedBackslash、Backslash の5例で 表・円・逆斜線・上線・引用符入りのセルを出力して再読一致、原本不変。
- Linux release で全1112064スカラーを store::encoding の encoded / first_unrepresentable に通して可否一致。成功時の scan 復号・バイト長一致、制御を除く7037組が §465 の正解と cmp 一致。読み方の一覧からの選択は別途。

## 467. #1346 JIS を選ぶ（JP-01、FR-002、QLT-008・013、ADR 0049）

- CP932 の次に JIS を追加。読み直し10件・書き出し6件。旧9件の試験を10件と新候補の存在確認に変更。cargo test --locked --lib --bin nene-ledger（app/application/core、reading_choice reading_memory export_format export_stage choosing_a_reading jis_shift）Linux・Windows 各22件、clippy と make conformance 806件成功。出力は §466 の5方式で確認。
- Xvfb、encoding だけでは保存前の検査が開いたので Reopen with a different encoding から jis0208 を指定。従来の CP932 → 試読 → Enter → 再起動、5文字8バイト（95 5C 81 60 81 5F 5C 7E）。F2 で末尾に x を追加、保存結果を od で照合。追加の78以外は原本通り。readings.v1.txt 内の版は2、jis-0201-0208 を記録。
- Windows 実機の別ディレクトリで上の保存後の表を F1 → charset → Enter → jis0208 → Enter。再起動後に JIS のまま6文字9バイト、原本 cmp 一致。日本語フォントでは逆斜線と円が似て見えるので README にバイト差も記載。自動認識で作成意図は推定しない。

## 468. #1348 JIS の元の行を再分割（JP-01・EDIT-14、ADR 0038・0049）

- reader は復号済みの行を渡す。修正前の raw_record_parser_distinguishes_jis_syntax_from_literal_text で、円+n がそのまま残り、逆斜線+n が改行になった。プレビューと確定の共通の record_cells で JIS の場合だけ 5C・7E の字を ASCII と交換し、既存の Records と value を通した後で同じ交換を行う。入力中の ASCII や符号化できない編集中の字も予約文字に使わない。
- 円で改行を逃がす、円を重ねる、円を引用符・上線を区切りにする、比較用 CP932 を検証。cargo test --locked --lib -p nene-ledger-application -- raw_record record_preview record_edit は Linux と Windows 各16件成功。application clippy --all-targets --no-deps、make conformance（806ファイル）、git diff --check 成功。

## 469. #1350 文字コードの案内（FR-034・LANG-01・JP-01）

- §467 から追跡。reading_hints_lead_to_reopening_before_inspection で英語・簡体字・繁体字の3言語は EncodingIssues が先頭と再現。通知の語に相当する ReadingAspect::Encoding.noun と一致する時にだけ ChooseEncoding も名前の頭と同順位とした。日本語と空欄時の最近使った操作は従来通り。
- 検査を履歴に入れた状態で6言語の文字コード・判別・検査名の先頭候補を確認。cargo test --locked --lib -p nene-ledger-application -- palette_search status_line::tests::encoding は18件成功。試験の失敗一覧を直接比較に直し入れ子の制限に適合、同じ18件、application clippy --all-targets --no-deps、make conformance 806ファイル、git diff --check 成功。

## 470. #1352 重複の入口と予定の案内（LANG-01・FR-034・ADR 0011）

- 重複の削除・dedup・remove duplicates などは query_prefix で :duplicates と空白を補い、抽出条件の入力で待つ。単数の duplicate や duplicate row / column は従来の複製の候補に残す。印刷の予定は印刷名などとの一致だけに絞り、fingerprint のような語に出さない。文言表に Print を追加。
- cargo test --locked --lib（application・core、palette_search row_query_alias wording::tests duplicate）29+8件、同2クレートの clippy --all-targets --no-deps、make conformance 806ファイル、git diff --check 成功。cargo build --locked -p nene-ledger、Xvfb 英語の F1 で encoding → Enter は読み直し10件（§469）、dedup → Enter は first / last と件数の確認案内で停止、print は英語の予定表示。

## 471. #1354 数値要約の測定（BIG-11・QLT-013・014）

- benchmarks §102 に再現手順、標準エラー読取のやり直し、時間・記憶・正解照合を記録。§86 の入力、§97 の DuckDB と照合。Windows の一時試験を取り外して git status と git diff --check を確認。
- 初画面・索引の既存の記録とも対応させ、機能表を実装済みに更新。外部比較に残りがあるため確認済みには含めない。

## 472. #1356 追加行の途中の欠落（KEEP-05・EDIT-14）

- row_query_distinguishes_moved_absence_from_inserted_blanks で第2列を先頭に移した短い追加行が [Some(""), Some("x")] になることを再現。try_added_cells の変換関数に値の有無を渡し、欠落に列変換を掛けない。質問・検査へは [None, Some("x")]、通常挿入は空文字2つ、出力は ;x と ;。
- cargo test --locked --lib -p nene-ledger-application -- record_columns save_planning export_planning column_summary row_query で既存113件成功。追加試験の出力だけ3列固定の試験関数で余分な区切りが出たので、同じ2列の TableChanges を write_export に渡して当該試験成功。製品側は同じ。application clippy --all-targets --no-deps、make conformance 806ファイル、git diff --check 成功。

## 473. #1358 数の読み取り（KEEP-01・BIG-11）

- 半角化とカンマ除去の前に必要性を確かめて借用。cargo test --locked --lib -p nene-ledger-core -- number_reading decimal comparison 33件、core clippy --all-targets --no-deps、make conformance 806ファイル、git diff --check 成功。
- Windows の同一入力で変更前後14回の集計結果を照合。benchmarks §103。計測用の viewer 試験は取り外した。

## 474. #1360 行配列の再利用（BIG-11・KEEP-05・QLT-014）

- cargo test --locked --lib -p nene-ledger-application -- export_planning column_summary row_query は63件、application clippy --all-targets --no-deps、make conformance 806ファイル、git diff --check 成功。短い行、途中の欠落、列移動、選択出力と中止を含む。
- Windows の同じ30万行で6組、ばらつきを調べるためさらに20組。benchmarks §104。試験用の計測部分は取り外した。

## 475. #1362 追加行の指定列（KEEP-05・BIG-11）

- 原本行と追加行で必要な幅と指定列の列挙を共有。通常保存は全列。対象外の値は取り出さず、列位置と末尾欠落の扱いを維持。
- cargo test --locked --lib -p nene-ledger-application -- record_columns save_planning export_planning column_summary row_query は115件成功。追加行の第3列だけを取り出し、通常保存・選択出力・幅の更新・中止を確認。application clippy --all-targets --no-deps、make conformance 806ファイル、git diff --check 成功。Linux release の測定は benchmarks §105。

## 476. #1364 追加行の表示幅（BIG-04・KEEP-05）

- 末尾からセルの存在を確かめる。編集表の値・短い行の境界・追加列の既定値は保存と共通。表示の差し替え1回につき列 ID は最初の追加行でだけ作る。
- cargo test --locked --lib -p nene-ledger-application -- record_columns raw_record added_row rows_follow_the_row は42件、application clippy --all-targets --no-deps、make conformance 806ファイル、git diff --check 成功。空の列集合、欠落だけの行と列移動後も値の列と幅を照合。Linux release 計測は benchmarks §106。

## 477. #1366 分割で生じた途中の欠落を表示（KEEP-05・EDIT-14）

- 第4列を挿入した短い分割行で raw_record_split_preserves_implicit_missing_before_an_inserted_column が第3列に Value("") を返して失敗。明示した末尾より右の原本列も、表示用に並べた空欄で埋めない。値を持つ追加列や明示編集はそのまま。式の見本にも resolved を使用。
- cargo test --locked --lib（application、core）の raw_record record_columns cell_edits added_row find_scope projected_join projected_duplicate column_transform は54+5件、見本の入力もそろえた後 raw_record_split formula_preview は application 8件成功。両クレートの clippy --all-targets --no-deps、make conformance 806ファイル、git diff --check 成功。

## 478. #1368 短い追加行の延長（KEEP-05・ADR 0024 決定4/5・0038）

- 5列の表で1列に分割した x の第3列に z を書くと x,,z,, を保存した。末尾の欠落の印が途中に移っても最後の値で切る。通常の追加行は表幅のまま。表示で1列を問う場合はその位置までを下限に渡し、未編集の行は走査しない。
- raw_record_split_extensions_keep_the_rest_missing は手入力と貼付けの各回で x,,z → Undo で x → Redo で x,,z。split_added_row_extends_only_to_the_last_new_value で通常保存と出力も一致。cargo test --locked --lib（application・core、raw_record record_columns cell_edits added_row save_planning export_planning）106+3件。試験の入れ子を関数に分け、表示側の幅の引数を調整後も同じ109件成功。両クレート clippy --all-targets --no-deps、make conformance 806ファイル、git diff --check 成功。

## 479. #1370 JIS の検査と符号化（JP-01・SAVE-04・QLT-014・ARC-013）

- 記憶を使う試作、短い値の処理、ビルド終了後の再測定と採用した方式を benchmarks §107 に記録。試作の clippy は不要な遅延評価と数値型の補完を指摘。独自の記憶を使う部分を除去し、中止試験の型を明示。既存の依存の機能だけを変更した。新規依存なし、許可先と Cargo.lock は不変。
- cargo test --locked --lib --bin nene-ledger（store・scan・app、encoding::tests jis_shift encoding_candidates shift_jis_roundtrip encoding_snapshot）Linux、Windows で各18件成功。5C・7E・NUL・1024バイトの前後・中止・先頭の問題文字を含む。store clippy --all-targets --no-deps、make deny、make conformance 806ファイル、git diff --check 成功。

## 480. #1372 JIS の問題文字と参考候補（JP-03・SAVE-04）

- cargo test --locked --bin nene-ledger -p nene-ledger -- encoding_snapshot encoding_candidates。6対の候補を通常保存と形式変更の両方で確認、問題位置・相方のバイト・再読込・再検査、髙①😀とチルダ・全角逆斜線には提案なし、円・逆斜線・上線は問題なし。Linux 10件、試験の複雑度11を指摘され符号化と検査の照合を分けた後 Linux と Windows 各10件成功、app clippy --all-targets --no-deps と git diff --check 成功。
- 両OSの debug 版で charset → jis0208、2・3行目の第2列を全角チルダと丸1へ変更、unrepresentable を実行。Xvfb 英語は貼り付け、Windows 日本語は文字入力。書けない2件・往復0件、U+FF5E に U+301C、U+2460 は候補なし。両方で原本 cmp 一致。Xvfb 内の Ctrl+C は E3 80 9C、次の問題へ Enter で3行目第2列へ移動。英語は案内行の末尾が切れたので #1373。§151 の CP932 と合わせて JP-03 を確認済みとした。

## 481. #1373 問題の説明の長さ（LANG-01・SAVE-04）

- §480 の再現。外部のデザイン相談用コマンドは権限管理専用で、権限変更なし。通常相談の短い2文の案から、セルごとの説明と保存前の再検査を残した。英語とスペイン語を短縮後、Xvfb 1024×640 の6言語で日本語にも切れを発見。日本語を短縮し640×480の日英西で再確認。スペイン語の問題行で U+FF5E の末尾も切れたので列名と状態を短縮し同じ画面で2件とも全文を確認。各回 cmp 一致。
- cargo test --locked --lib（application・core、encoding_candidate_hint encoding_wording wording::tests）1+8件、両クレート clippy --all-targets --no-deps、make conformance 806ファイル成功。最後のスペイン語変更後は core wording::tests 8件、git diff --check 成功。

## 482. #1376 円と上線の長さ（JP-02・JP-04）

- Linux release で全1112064スカラーを1字ずつ store::encoding::encoded に渡し、成功時の長さを TextEncoding::encoded_length と比較。変更前は CP932・EUC-JP の U+00A5 と U+203E が2対1バイト（5C・7E）。変更後 JIS 7070、CP932 7521、EUC-JP 7520、Windows-1252 256件すべて一致。入力規則と詳細の幅は check_width に分け、¥‾1 は上限4を超える。
- cargo test --locked --lib（application・core、encoded_lengths cell_rules detail_pane detail_painter shift_jis_roundtrip）6+13件、scan --test encoding encoded_lengths_match 1件、core・application clippy --all-targets --no-deps、make conformance 806ファイル、git diff --check 成功。Xvfb の CP932 に ¥‾ を貼ると2文字・2バイト・4桁。Ctrl+S の往復注意1件、既定取消、Esc 後に原本 cmp 一致。

## 483. #1378 詳細欄と保存時の符号化可否（JP-03・JP-04）

- 詳細欄の簡易判定は基本面内の字や Windows-1252 で不正確だった。両 UI が呼ぶ Viewer の描画に store::encoding::first_unrepresentable を渡した。文字の表は増やさず、表なしの Document::frame 単独は従来どおり。
- cargo test --locked --lib --bin nene-ledger（application・app、detail_pane detail_painter pane_counts_bytes pane_uses_saving）Linux と Windows GNU で各7+1件成功。JIS「¥①😀」→2460、Windows-1252「€山」→5C71、CP932「①♥😀」と EUC-JP「¥♥😀」→2665。テストの変数名重複を直して両クレート clippy --all-targets --no-deps、make conformance 806ファイル、git diff --check 成功。
- Xvfb の CP932 へ「①♥😀」を貼ると保存前の詳細に ♥ U+2665、Ctrl+S で同じ字と2行2列を示し原本 cmp 一致。

## 484. #1380 追加行の末尾の判定（BIG-13）

- 後半16,000列の未編集セル読み取りが通常722.361 → 0.873 ms、分割814.029 → 2.250 ms（benchmarks 第108節）。設定・上書き・取消・try_map_values の途中エラーでも欠落数を同期。
- Linux release で同じ追加行の9列を未編集・欠落・文字ありの全19,683通りに順次更新し、配列の右端と連続した末尾の欠落から独立に期待値を計算。幅・列番号0〜11の added_width と resolved 各236,196件一致。
- cargo test --locked --lib（core・application、cell_edits raw_record_split added_row record_columns）4+36件、app --bin nene-ledger prepared_edits 6件成功。テストの数値型を明示して core clippy --all-targets --no-deps、make conformance 806ファイル、git diff --check 成功。

## 485. #1382 先頭の判別標本がほぼ ASCII の表（OPEN-09・OPEN-17）

- 初案の4 KiB延長は誤読する位置が変わるため見送り。初案のテストで既存範囲に不正バイトを入れて UTF-8 維持を期待していた箇所も訂正。画面と --dump は先頭の行を読む前に判別を共有するため、初回の判別で条件付きで末尾も調べる。ADR 0015・FEATURES 更新。
- cargo test --locked --lib --bin nene-ledger（core・app、encoding_guess opening::tests）最終版は Linux・Windows GNU 各14+16件。保存済み指定の優先、末尾由来の通知、末尾の NUL、先頭と末尾の間の復号失敗、絵文字、切り詰めを検査。文書コメントとテストの複雑度を直し、両クレート clippy --all-targets --no-deps、make conformance 806ファイル、git diff --check 成功。
- benchmarks 第109節に試作と最終版。Linux debug 製品と Python で境界152件と離れた末尾12件の値が一致、原本不変。

## 486. #1384 無題の言語切替（LANG-03）

- 日本語リテラルと set_language での再描画を調査。言語選択のタグ列は言語を戻せるよう共通のまま。Xvfb の --new で英語起動→F1 lang 日本語プレビュー→Esc→再度開いて確定。変更前は画面が日本語でも Untitled のまま。変更後の xprop _NET_WM_NAME は Untitled → 無題 → Untitled → 無題。画面もプレビューで無題。再試験時にスクリプトの一時パス変数が抜けたため設定して再実行した。
- 無題の生成を Document に移し、保存後は言語を変えてもファイル名を維持。未確定の入力には未保存印がないため、テストで入力確定後に韓国語の画面と窓の印を照合した。
- cargo test --locked --lib --bin nene-ledger（application・app、untitled blank_table saving_as_takes startup_）Linux 10+4件、Windows GNU 10+5件、両クレート clippy --all-targets --no-deps、make conformance 806ファイル、git diff --check 成功。

## 487. #1386 1.4.0 の候補を作成（ADR 0032・0035、QLT-013、LANG-01）

- 機能の区切りは 5e7d965。Cargo.toml と Cargo.lock のワークスペース10件を 1.4.0 に統一。同梱の説明書、変更点、掲載原稿と画像を更新。既存の出力先に同名のファイルやディレクトリがないことを確認した。
- make msix-check で版28例・引数2例と 1.4.0 → 1.4.99.0。bash tools/dist.sh、bash tools/msix.sh で Windows x64 release・著作権表示照合・SDK による作成成功。[包みの SHA-256 と6言語の原稿](../store/README.md)。Python zipfile で両方の CRC、実行ファイル・checks 内3ファイルの同一性、MSIX の宣言と前版を照合。exe --version は NeNe Ledger 1.4.0。
- MSIX から取り出した exe を Windows 上で専用設定とともに起動。tools/winui.ps1 で6言語各4枚を撮影した。最初の試行は PowerShell の座標引数が分割され、次は行番号欄の幅の変化で別のメニューに入った。その画像は不採用。列の境界を測って再試行し6窓とも通常終了。見本の前後 SHA-256 一致。各12行から2行を隠した数量合計219・平均21.9、日付の変換候補12行。24枚を目視し、全て元の PNG とバイト一致・1366×768 を検査した。
- 見本とは別に UTF-8 BOM と CRLF・LF 混在、最終改行なしの表で 360 を 365 に編集し、1,000 の行を隠して :save-visible。原本不変を確認し、別ファイルが 365 と 300 の2行、通常保存後は 365・1000・300 の3行。両ファイルを BOM と改行込みで期待バイトと照合。閉じて再度開き、3行と :preset の2候補を確認した。
- Microsoft Learn の掲載手順と画像要件を確認。初回の資料取得で応答を配列として扱い失敗し、文字列として再取得。原稿を見出し別に読み、短い説明45〜137字、制限込みの説明617〜3951字、新機能61〜299字、機能8〜20件、説明付き画像各4枚、検索語各7件。言語の設定と MSIX の6言語を照合。
- Get-AppxPackage では既存の Store 版 1.3.99.0 を確認。管理者権限がないため WACK は実行していない。開発登録・Store への提出・公開タグの作成なし。抑制追加とスキーマ変更なし。
- Windows 側に各言語の入力欄ごとのテキスト、画像、包み、照合用一覧と検査手順を準備。73ファイルを SHA-256 で再照合。Windows からコピーした画像の実行属性を外した。リリースノートは公開時にそのまま添付するため、同梱規則の説明には公開予定タグの絶対 URL を使う。タグの公開まではリポジトリ内の packaging/checks/README.md を参照。make conformance 812ファイル、git diff --cached --check 成功。

## 488. #1388 1.4.99.0 x64 の WACK（ADR 0035・QLT-013）

- #1386 の候補と 47c5f36 の tools/wack.ps1 の一致を照合。既存の Store 版の登録を確認し、Ledger と appcert が起動していないことを確認し、設定を退避してハッシュを照合。管理者 PowerShell で wack.ps1 -Package に MSIX を指定。appcert reset と test が終了し終了コード 0。XML の REPORT 属性 OVERALL_RESULT は WARNING。TEST ごとの RESULT は PASS 22、WARNING 1、FAIL 1。[項目別記録](../store/README.md)。XML はローカルに保存し SHA-256 は `1d15e8e278a8a7495c8eac88c44e472ce5ac3b6cac97c4d750eb98dbd5440a08`。
- 追加報告 dNX を前版と候補の exe 内で大文字小文字を区別せず検索。前版は0、候補は ASCII 2箇所、UTF-16LE は両方0。Rust ソースにも該当名なし。Python struct で PE を読み、ファイル位置 0x54937c と 0x54a06c はいずれも .pdata（先頭 0x536600）の12バイト単位のエントリの先頭から8バイト目（0起点）。値 0x584e64 と 0x586e64 は .xdata の範囲 [0x551000, 0x5910e0) にある。[Microsoft の x64 例外処理仕様](https://learn.microsoft.com/en-us/cpp/build/exception-handling-x64?view=msvc-170)に照らして例外情報への相対アドレスと判断。検査器が照合した位置自体は XML にない。
- 検査後の SHA-256 は第487節の MSIX と同一。設定の退避先と diff -qr 一致。Get-AppxPackage で 1.3.99.0、署名種別 Store、状態 Ok を再確認。登録変更、提出なし。検証記録のみで製品変更なし。

## 489. 全画面で表を上端まで広げる（GitHub #1394・WIN-10・FR-025・ARC-011・QLT-013）

- `cargo test --locked --offline -j1 -p nene-ledger-core -p nene-ledger-application --lib -- window_chrome:: fullscreen_preserves title_bar status_band --test-threads=1` で core 11件、application 7件成功。帯を出しても表の原点は変わらず、未保存の印を状態の行に残す。初回はメニューを閉じても次に指を動かすまで帯が残った。帯の外で一覧を操作している状態を区別し、`closing_the_menu_hides_the_overlay_only_outside_the_bar` を追加した。
- Windows の debug 版で 120 DPI と左の負座標の 144 DPI、各通常・最大化から F11 を往復。全画面は各画面の 3840×2160、復帰後の GetWindowRect・IsZoomed・GetDpiForWindow は4例とも元と一致。各倍率で窓にマウスとキーのメッセージを送り、PrintWindow で上端の帯、操作の一覧から Esc で列見出しが戻ること、先頭データ行の2列目を押して同じセルが選ばれることを確認。
- X11 の debug 版を Xvfb 1440×900 と JWM で起動。通常・最大化からの F11 往復、wmctrl による全画面解除で元の配置に戻る。上端から一覧に移り Esc で閉じた直後の画面が全画面に入った直後と画素単位で一致。先頭データ行の2列目を押して編集し、状態の行の「●」と復帰後の題名の「●」、編集値と選択位置を画像で確認。
- `make conformance`、`make lint`、`make lint-windows` 成功。分割表示との組み合わせは #881 で確認する。

## 490. #881 同じ表と別の表の2ペイン（ADR 0050・ARC-011・FR-025・FR-026・FR-032・QLT-013）

- `cargo test --locked --offline -j1 -p nene-ledger-core --lib -- pane_split:: wording::tests:: --test-threads=1` 10件成功。小さい窓でも分割した領域と境界が重ならず、タイトルバーを除く。6言語の文言を検査。
- application の `client_bands:: pane_position:: restoring_a_pane command_id:: palette_search::` で位置の復帰、短い表の上限、詳細欄と表の配分、検索を検査。初回26成功・日本語の別名重複1失敗。表示名に「ペイン」がある操作から同じ別名を外し、command_id と palette_search の22件成功。
- `cargo test --locked --offline -j1 -p nene-ledger --bin nene-ledger` で `split_panes_` と `separate_panes_` の計8件を対象ごとに実行。クリックと選択、共有編集と取り消し、並べ替え・絞り込みと解除、読み方の確定、150行と40行の同期と解除、式の対象と履歴、別表への貼り付けとF11、閉じる順と取消、保存先の衝突と保存中の切替を確認。初回コピー試験では入力確定後の選択移動と末尾の改行を期待値に反映しておらず修正。8件成功。
- `bash tools/windows-tests.sh separate_panes split_panes_share startup_file_failure pane_split:: stacked_panes_keep` で当時の対象9件成功。別表の起動・保存と窓の位置計算を含む。式と投影、読み方の追加試験は Linux で実行。
- debug 版の窓を Windows 120 DPI と X11（JWM）で操作。F1 から左右分割、右側をクリックして PageDown、同期後に PageDown、F11 往復、上下分割と解除を画像で確認。Windows は 1450×900 → 3840×2160 → 元の位置と寸法。X11 は初回 1024×640 の上下分割で詳細欄が大きく本文が1行になった。分割時の詳細欄を状態の行を除く高さの4割以内にし、各表の本文5行、ファイル名、操作対象と同期の印を確認。
- `cargo fmt --all --check`、`make conformance`、`make lint`、`make lint-windows` 成功。`make doc-check` は既存の export_planning.rs から exported_row_checked への参照を解決できず失敗。リリース準備で別途対応する。

## 491. #1397 1.5.0 の配布候補（ADR 0032・0035・0050、QLT-013）

- 機能の区切りは 74cb653。Cargo.toml と Cargo.lock の10件を1.5.0に統一。第490節で見つけた書き出し処理の文書リンクを完全修飾し、`make doc-check` 成功。書き出し処理の変更はない。
- `make msix-check` の版28例・引数2例と 1.5.0 → 1.5.99.0、`bash tools/dist.sh`、`bash tools/msix.sh` 成功。著作権表示を照合。Python zipfile と hashlib で ZIP の11ファイル、MSIX の16ファイルを元と照合し、MSIX の18項目のブロックマップと格納ファイル一覧を検証。両方の exe は同一。[ハッシュと掲載原稿](../store/README.md)。
- MSIX から展開した exe を Windows で専用の設定とともに実行。初回の撮影ではファイル選択画面に同じ番号の一覧項目とボタンがあり選択が完了しなかった。UI Automation の対象を起動したプロセスの編集欄とボタンに絞り、6言語で実際に2ファイルを開いて各4枚を撮影。PNG 24枚の寸法・重複、見本12ファイルの不変、説明数・機能数を検査。日英は機能21項目を20項目に整理。
- 英語表示で左右の表を別々に編集。初回は試験が左側の11月を選び、12月を期待した照合で不一致。対象を確認して右側の12月も独立に試験。11月は51を64に、12月は63を64に変更。両試験とも編集後に F11 を往復し画面が一致。保存後に対象の1セル以外と隣のファイルが元のバイト列と一致。12月は UTF-8 BOM、混在する CRLF と LF、末尾改行なしを保持。
- ZIP を Windows で展開し、同梱の keep-values.csv を開いてアプリ情報の1.5.0と F11 前後の画面一致を確認。既存の Store 版は1.4.99.0。管理者権限がないため WACK 未実施。開発登録、インストール版の更新、提出、公開、タグ作成は行っていない。

## 492. #1401 別の表の外部変更と保存先の競合（SAVE-01・11、FILE-01、QLT-013、ADR 0025・0039・0050）

- 修正前は非選択の原本を同名置換してペインを切り替えると、確認が出ずに古い索引で再読した。
  別の表への切替時と窓の再アクティブ化時に既存の監視を通し、外部変更中の同期追従を止める。
  最初のクリックで新しい確認に回答しない。保存経路・印・退避可否の判断は共通のまま。
- Linux の nene-ledger バイナリ試験で switching_to_a_replaced、activation_protects、
  neighbor_save_as、separate_panes、split_panes の11件が成功。取消後の未保存状態、
  直接更新後の元の表示、隣で書込中の別名保存先と完了後の原本の保護を確認。
- store の outside_process_preserves_concurrent_changes は保存先の印を取った直後と
  一時ファイル書込後の最終確認直前に子プロセスで更新・同名置換・削除する。
  Linux の関連5件で外部の内容または削除状態を保ち、一時ファイルを残さないことを確認。
- Windows 実機で tools/windows-tests.sh によりアプリ10件（切替・同期・退避可否・保存開始時の
  競合・削除共有ロック）、write_access 1件、saving 5件（子プロセスの6条件、保存先変更・
  新規作成・再試行・取消）が成功。開いた表の外部変更は別ハンドルでも検証。
- 共有フォルダーは未検証。印が同じ変更、最終確認から置換までの競合は検出を保証しない。
  ADR 0025 の手動 retry_replace は呼出時の印を使う。今回のアプリの自動再試行とは別である。
- 追加で Linux と Windows の another_process_changes_the_open_table_before_save が成功。
  開いて編集した表を別プロセスで直接更新・同名置換・削除し、保存開始が止まり、確認が出て、
  編集差分全体が同一で、外部の結果が保たれることを確認。原本の表示行と編集差分は別に保持する。

## 493. #1416 保存前の行構成と原本セルの集計（#1400、DIFF-04・SAVE-01・04・11）

- cargo test -j1 --offline --locked -p nene-ledger-application --lib -- save_summary_ save_rows_ --test-threads=1 で5件成功。
- SaveRows は RowOrder の区間を走査し、追加後の削除、残る原本行の相対順、未確定と0件を区別。
  100億行は区間上の論理件数。表示行の出力は ExportView の見出し込み件数を使用し、対象外を削除に数えない。
- SaveCellCounts は残る原本行・列に限定し、原本の復号値と CellEdits::effective を比較。
  追加行・列は構成の変更として別扱い。直接編集は対象原本行単位、列変換は保存時の区間走査を使う。
  引用符、先頭ゼロ、欠落と空文字、元に戻る変換、削除済みの編集、非表示行、同じ行の複数変更、
  例の上限3件、中止時の集計破棄を確認。非表示判定には原本行番号を渡す。
- make lint・make conformance（823ファイル）成功。画面と保存動作は未変更。
  表示行出力のセル比較は未対応として失敗を返す。表示への接続、形式と列の表示、再編集時の破棄、
  実ファイル計測、Windows 確認は #1400 に残る。

## 494. #1400 保存前サマリー（DIFF-04・SAVE-01・04・11、FR-028・034、QLT-013・014）

- パレットで `:save-summary` は全行・保存順、`:save-summary visible` は `:save-visible` と同じ見出し・表示順。
  保存先を受け取らず、上書き許可も保持しない。未確定・失敗・中断時に部分件数は出さない。
  行と列の構成変更は残存原本セルの値の変更とは別に扱う。例は原本の行・列の1始まりの位置を最大3件。
  UTF系のBOMはバイト数、改行は原本で使う種類と新規行の方式を分けて示す。
- Linux で cargo test -j1 --offline --locked の対象を限定。application の save_summary_ と save_rows_ で
  表示順・見出しと選択列、挿入後の位置、非表示判定を確認。アプリの save_summary_palette で取消と
  原本不変、表示範囲と再編集後の結果破棄、visible_copy_ で既存の出力を確認。
- Linux の開発用ビルドで単回計測。UTF-8・LFの見出し `id,name` と
  `123456789,abcdefghijklmnopqrstuvwxyz0123456789` を100万行（計47,000,008バイト、2列）。
  索引完了後、先頭データ行の第1列を x に変更。パレットを開いてコマンドを入力してから
  集計結果の最初の frame 生成まで2.594 ms。前後の /proc/self/status の VmRSS 差は +464 KiB。
  第2列に upper を適用し、再集計開始30 ms後の Esc から frame 生成まで2.594 ms。
  OSの画面転送、索引作成、最大常駐量、並べ替えと抽出の併用はこの計測に含めない。
  この計測後に表示範囲の逆引きを変更。計測した全行・表示条件なしの分岐に逆引きはない。
- Windows で bash tools/windows-tests.sh save_summary_ save_rows_ visible_copy_ を実行。
  アプリ6件・application 10件成功。Linux でも save_summary_commands_are_discoverable が成功。

## 495. #1402 左右のキー照合（DIFF-01・FR-028・034、ADR 0050・0051）

- Linux の cargo test -j1 --offline --locked -p nene-ledger-application --lib -- match_builder_ match_spec_ --test-threads=1 が4件成功。
  先頭ゼロ・空白・複合キー内の区切り、欠損優先、片側重複、比較列なし、上限・中断・入力件数の不一致、
  対応列の範囲と重複を検査。左右各1万件の同一キーは一組に左右各1万行を保持する。
- パレットで `:match 1=2` は存在検査、`:match 1=2,3=4 5=6` は複合キーと比較列。
  6言語の件数表示は左と右を独立に集計し、両入力の総数を検算した後だけ表示する。
  キー列も比較列も保存順。追加行の行IDと原本行の行IDを区別する。
- Linux の cargo test -j1 --offline --locked -p nene-ledger --bin nene-ledger -- match_tables_ --test-threads=1 が2件成功。
  右側を操作しながら左の未保存セルを照合し、一致・変更・左のみ・右のみ各1件を確認。
  左原本を外部削除すると結果を破棄して再実行を拒み、右原本は不変。Windows 実務例は #1405 で確認する。

## 496. #1403 例外の確認・移動・出力（DIFF-02・JOIN-03、ADR 0005・0050・0051）

- Linux で cargo test -j1 --offline --locked -p nene-ledger --bin nene-ledger -- match_review_ match_tables_ --test-threads=1
  を対象ごとに実施。既存の2件と例外確認4件成功。cargo clippy の application と本体、make conformance 838ファイル成功。
- 1.5.0 日本語版の11月120行・12月85行を `:match 1=1,4=4 3=3` で両方向に照合。
  一致82、変更3、11月だけ35、12月だけ0。Python csv の独立集計とも一致。出力は見出しと例外38行、両原本は不変。
- 改行を含む値、非表示の左行への移動、重複した左2・右1を別候補として巡回、並べ替え後の右行への移動を確認。
  移動先が非表示のときだけ移動先の表示条件を解除する。表示値は80文字まで。CSVには元の値を出力する。
- 出力は左原本の拡張子を exceptions.csv に替えた新しい名前に限定。UTF-8 BOM・CRLF。
  同名ファイルの出現、確認後の外部置換で上書きしない。追加行の原本番号欄は空で保存順を別に出す。
  本処理はセルに含まれる数式のような文字列もそのまま出す。表計算ソフトへの取込時は列の扱いを確認する。

## 497. #1404 照合条件の再利用（AUTO-01・02 の照合部分、ADR 0051）

- Linux の cargo test -j1 --offline --locked -p nene-ledger --bin nene-ledger -- match_rule_ --test-threads=1 が3件成功。
  ファイル名と左右の列順が変わった次月の表で、再対応の確認後の分類と件数が手入力と一致。
  見出しなし・必須列の欠落・同名列・未知の版を拒否。取消、作成先の競合、確認後の条件差替えで原本不変。
- UTF-8 の .nlmatch は先頭行が NeNe Ledger Match 1 all、2行目は保存時の :match 条件、
  3・4行目は left と right の各ラベルに空白と見出しのCSVを続ける。全行対象で入力値と出力先は含めない。
  一段で欠けのない見出しを要求し、改行入りの名前は扱わない。1 MiBまで。条件ごとの見出し解決は
  列テンプレートと共通。全操作の記録や複数段の処理の再生は後続版。
- 対象の cargo clippy、make conformance（840ファイル）成功。Windows 実務例は #1405。

## 498. #1405 1.6.0 の実務例と配布候補（QLT-013・014、ADR 0032・0035・0051）

### 同一入力の照合計測

テスト用実行ファイル（最適化なし、各1回、直列）の Viewer で両表の索引を完成させ、パレットを開いて `:match 1=1 2=2` を入力してから結果が確定するまでを測定した。ファイル生成と初期索引作成は含まない。専用プロセスのピークは入力準備も含み、照合だけの増分ではない。

両表は同じ UTF-8、LF、見出し id,value。i を0から49999まで増やし、10の倍数ならキー0、ほかはキー i、値は i を十進表記で出力。各558,900バイト。各5万行のうち重複キーに属する行は5,000行（10%）。45,001組中、重複は1組。両OSとも再実行の開始直後に Esc 相当で取り消し、再描画時に結果が残らず、両入力のバイトが一致した。

| OS | 経過時間 | プロセスのピーク |
|---|---:|---:|
| Linux | 1.051 s | VmHWM 59,636 KiB |
| Windows x64 | 1.209 s | PeakWorkingSet64 54,337,536 bytes |

上限付近の時間・メモリー、複数回のばらつき、最適化版の速度は未測定。両OSのメモリー指標は直接比較しない。計測用の一時試験は配布物に含めない。

### 機能と配布物の確認

- `cargo test -j1 --offline --locked -p nene-ledger --bin nene-ledger -- release_160 match_rule_ match_tables_ match_review_ save_summary_palette --test-threads=1` は Linux 12件成功。`bash tools/windows-tests.sh release_160 match_rule_ match_tables_ match_review_ match_spec_ match_builder_ save_summary_ save_rows_` は Windows で app 12件、application 11件成功。
- `release_160_reuses_rules_reviews_sources_exports_and_checks_save` は請求100に入金60と40、倉庫A/Bと商品01、試料001と1を使用。条件を保存して開き直し、再適用、例外から左の元行、再照合、例外CSV、保存前確認、両入力の不変を検査。初回の期待値を本文先頭の内部番号0に修正。複雑度超過は結果とCSVの検査を関数に分けて解消。
- `make lint lint-windows conformance`、`cargo fmt --all --check`、`git diff --check`、`make msix-check`（28例と引数2例）、`bash tools/dist.sh`、`bash tools/msix.sh`、`make doc-check` 成功。掲載6言語の項目数、短い説明・機能の長さ、画像説明各4件を検査。
- 初回は作成途中の試験追加で再リンクされ、2つの exe が異なったため不採用。ソース確定後に両方を再作成。ZIP の SHA-256、CRC、全11ファイルを原本と照合（説明等の CRLF 変換込み）。MSIX の版・x64・起動先・CRC・原本16ファイル・全18件のブロックマップを照合。両者の exe とビルド出力は同一。
- Windows で ZIP を展開し keep-values.csv を起動。F11 往復、保存前確認の出力18行・変更0、版表示1.6.0を確認。日本語画面では英語の About 検索で一致せず「このアプリについて」で確認。管理者権限がなく WACK 未実施。Store 経由の導入・更新は未検証。

| 候補 | SHA-256 |
|---|---|
| NeNeLedger_1.6.99.0_x64.msix | `bd07aff1819a8e3ea8e51730c5dcf2e399565ec12fcf9eb4c1ea330be1dfd7f7` |
| nene-ledger-1.6.0-windows-x86_64.zip | `432aa11878b51ce851d1d94d4353e578a46a4b81c5c411b9d87413a8006d1ed0` |
| nene-ledger.exe | `295ef0d85e10b87cd784cd5ba70318cdf42fd5eadbb17e5158ca10729ff719fb` |

## 499. #1423 1.6.0 の管理者検査（QLT-013、ADR 0035）

- 第498節の MSIX と同じ SHA-256 を検査前後に確認。初回の昇格では報告なし。絶対パスで管理者 PowerShell から `tools/wack.ps1 -Package NeNeLedger_1.6.99.0_x64.msix` を再実行し、XML の REPORT 属性 OVERALL_RESULT は WARNING。TEST の OPTIONAL と RESULT の集計は [Store 記録](../store/README.md) を参照。XML はローカル保管、SHA-256 は `747fd085569c227384071209c88bcd2308323615ad715192fa77f0d4d052edae`。
- 同一ハッシュの ZIP 内 exe で keep-values.csv を開いた。GetDpiForWindow は120。GetWindowDpiAwarenessContext の戻り値と Per-Monitor V2 を AreDpiAwarenessContextsEqual で比較して真。異なる倍率間の移動は今回未検査。
- `grep -abo DnX` と `objdump -h` で exe の唯一の該当位置 0x567364 が .pdata（先頭 0x565a00）の12バイトのエントリーの末尾4バイト 44 6e 58 00 に当たると確認。例外処理情報の RVA 0x586e44 は .xdata 内で、文字列の誤検出の可能性が高い。新規ウィンドウは adapters-windows の new_window.rs で自分の exe を起動する。crates 配下の Rust コードに cmd.exe の直接記述は見つからなかった。WACK の判定自体は変更しない。

## 500. #1425 2ペインの区切りの見た目とドラッグ（ADR 0050 の追記、ARC-011）

- 見直しの観点：視覚デザイン、Windows の操作感、アクセシビリティ（WCAG 2.2 AA）。3 つの観点で別々に評価した。どれも、従来の 3 画素の `cursor` 色の帯がセルのカーソル・モードの印と同じ色で注意を奪い、固定位置で動かせることが分からない、と指摘した。採った結論：普段は窓の飾りの色（`title_bar`）の 5 画素の帯に、両の長辺の `border` の 1 画素の線、中央に 2×2 画素の点 3 つ（`gutter_text`）を描く。指が乗れば帯は `button_hover`、点は `text`。強調の色はドラッグ中の帯だけに使う。当たり判定は帯の両側に 2 画素ずつ足した 9 画素（2.5.8 の 8 以上）。帯は配置で確保し、表の当たり判定とは重ならない。
- 操作：左右の分割では ↔、上下の分割では ↕ のカーソル。ドラッグ中は配置をその場で変え、真ん中から 8 画素以内では半分に吸い付く。Esc で始める前の割合に戻し、ダブルクリックで半分に戻す。区切りを押しても操作中のペインと選択は変わらない。割合は千分率で持ち、窓の大きさを変えても保つ。各ペインの最小は、左右で 200 画素（行番号と約 1 列半）、上下で 120 画素（どちらも 100% のとき）。窓がそれより狭ければ半分ずつ。ドラッグの代わり（2.5.7）として、パレットに「このペインを大きくする／小さくする」（区切りを除いた長さの 5%）と「ペインの大きさをそろえる」を 6 言語で足した。
- 修正した不具合：左右の分割で、先のペインの列の塗りが区切りの向こうへはみ出し、後のペインの行番号と最初の列を隠していた（修正前の画面で 住所 の列が x≈597 まで塗られていた）。先のペインから描き、後のペインの地を塗ってから重ねるように直した。
- 試験：core の `pane_split` 6 件（1 点は 1 つの領域にだけ属する・窓の大きさを変えても割合を保ち最小で止まる・指の位置と吸い付き・5% の段階と最小・つかめる範囲）、application の `pane_divider` 2 件（帯の外に描かない・強調の色はドラッグ中だけ・点 3 つが中央）、app の `dragging_the_divider_resizes_panes_without_touching_cells` と `pane_size_commands_replace_dragging_for_the_active_pane`。`make lint lint-windows conformance doc-check` 成功。`cargo test --workspace --no-fail-fast` では、本変更と関係のない `document::tests::a_table_without_a_header_gets_a_row_of_column_numbers_to_press` 1 件だけが落ちる。この 1 件は origin/main `a9ff5cc` でも同じく落ちる。同じく main で落ちていたパレットの総数の試験 2 件（66 と書かれていたが実際は 73）は、3 件足した 76 に合わせた。
- 画面：Xvfb（1024×640）で、修正前後の左右・上下の分割、ドラッグ途中（github-light・150%）、ドラッグ後（35:65）、指が乗った状態を撮った。xdotool の押す・動かす・離すで、配置がその場で変わり、セルの選択が変わらないことを確かめた。設定は一時フォルダーの `XDG_CONFIG_HOME` に置き、開発機の設定は変えていない。
- Windows（追記）：main `ffe2ad9` を `make build-windows` で作った exe を Windows の一時フォルダーに置き、`tools/winui.ps1` で操作した（窓へのメッセージで送るので、ほかの窓とマウスのカーソルは動かない）。日本語の画面で F1 → `sayuu` → Enter で左右に分割し、区切り（x=551）で down・move・up を送った。ドラッグ途中は帯が強調色になり、離すと配置は約35:65 で止まり、両ペインが並べ直された。PrintWindow で4枚撮影。
- 確かめていないこと：人の手で触ったときの手応え・カーソルの形（メッセージでは見えない）・高 DPI と倍率の異なる画面の間の移動。割合を次回の起動まで覚えること（今回は同じ窓の間だけ保つ）。押している間のホバーの遅延表示（指が乗ればすぐ変わる）。

## 501. #1428 検査規則を見出しの名前で再適用する（#1406 の1段目、VALD-02・05、FR-027）

- 経路：既存の `:save-checks`・`:open-checks`・`:preset` と規則ファイル（版1・2）の形を変えず、`name=`（#1306 で入れた見出しの照合）を列の読み替えに使う。新しい `application::check_columns` が、保存の前に名前を足す `with_names` と、読み込みの後に列を読み替える `reapply` を受け持つ。読み込みは列の幅を問わずに規則を読み、読み替えた後に対象の表の幅で形を確かめる。
- 保存：見出しのある表なら、`name=` の無い規則に現在の見出しを足す。空白や `"` を含む見出しは引用して書く。見出しの無い表、`;`・制御文字を含む見出し、同じ見出しが複数ある列には足さず、番号のまま保存する。
- 読み込み：`name=` の規則は、現在の表で見出しが完全に一致する列へ当て、「列 2 → 列 4  見出し」を一覧に出す。見出しが無い・複数ある・表に見出しが無いときは、元の番号へ戻さず検査欄を変えずに止め、その見出しを示す。`name=` の無い従来の規則は番号のまま読む（範囲外は従来どおり「規則または列番号が不正です」）。同梱の Shopify 顧客の規則は `name=` を持つので、列の順が違う書き出しにも当たる。弥生の規則は番号だけなので変わらない。
- 語：`NameMissing`・`NameAmbiguous`・`Moved` を6言語で足した。
- 試験：application の `check_columns_follow_headers_after_columns_move`・`check_columns_refuse_missing_repeated_or_headerless_columns`、app の `check_rules_follow_header_names_into_reordered_tables`（`:check 2 num` → `:save-checks` → 列の順が違う表で `:open-checks` → `:checks 1 name=price num` と移動の一覧 → Enter で検査 → 見出しを変えた表では止まる）。`make lint lint-windows conformance` 成功。`cargo test --workspace --no-fail-fast` は既存の #1427 の1件を除き成功。
- 残り：全行／表示行の区別と対象件数の表示（#1406 の2つ目のチェック）。複数行の見出しは `checked_column_name` の連結名（「n / 円」）で照合する。Windows の実機の画面は未確認。

## 502. #1406 検査の対象範囲と件数（VALD-03、FR-027）

- 状態の行で、前回の検査の違反件数と非表示の件数の後に「全 N 行を検査」または「絞り込み後の N 行を検査」を出す。どちらが出るかは、検査の規則のほかに絞り込みの条件（filter・any・where）を同時に適用したかどうかで決まる。違反の理由の表示と `:faults` による違反セルへの移動は従来どおり。
- 数え方：`RowQuery` は検査の規則を 1 つの条件（check slot）にまとめ、ほかの条件と AND で結んでいる。走査ではほかの条件を先に評価し、それを満たした行だけを数えてから規則の条件を評価する。AND の評価する順を入れ替えただけなので、結果は同じで評価の回数も増えない。数は `QueryResults` が持つ。非表示の行も検査の対象として数える。
- 試験：`row_query_check_scope_counts_rows_examined_inside_other_filters`（規則だけなら 4 行中 4 行を全行として検査し違反は 2 件。絞り込みが規則の前にあっても後にあっても 2 行を絞り込み後として検査し違反は 1 件。規則が無ければ範囲を持たない）。app の `check_rules_follow_header_names_into_reordered_tables` に「Checked all 2 rows」の表示を追加。既存の `column_check_explains_rows_rechecks_edits_and_keeps_hidden_values` では、違反件数と非表示の件数が後ろの文言で押し出されないよう、範囲の文言を非表示の件数の後に置いた。`make lint lint-windows conformance` 成功。`cargo test --workspace --no-fail-fast` は既存の #1427 の 1 件を除き成功。
- 速さ：同じ条件を同じ回数だけ評価し、足したのは 1 行ごとの数の加算だけなので、計測はしていない。状態の行が狭いときは、範囲の文言は従来の「…」で省かれることがある。

## 503. #1436 2ペインの区切りを線1本にする（ADR 0050 の追記、ARC-011）

- 施主の指摘（2026-12-17）：区切りは単純な線だけで、周りと馴染みつつ締まって見えるようにしたい。点は要らない。スクロールバーとの兼ね合いと色が問題かもしれない。第500節の帯（5 画素・両側の線・点 3 つ・ドラッグ中の強調色）を改めた。
- 決め方：画面の画像 6 枚を、製品デザイン・Windows の UI・色と視覚階層の 3 つの役のサブエージェントに別々に見せた。3 つとも、主因は色より「線・隙間・線・点」の数で、`border` の線 1 本にし強調色を使わないのがよいと答えた。割れたのは指が乗ったときで、太くする案が 2、色だけの案が 1。通りすがりに線が太くなるとちらつくので、色だけにした。
- 形：線は `border`、100% で 1 画素（窓の縁・詳細ペインの境と同じ）。指が乗れば同じ太さで `gutter_text`。ドラッグ中は表を動かさず両側に重ねて 3 倍の太さの `gutter_text`。つかめる幅は 9 画素のまま。
- 区切りに接する所：右の表の詳細ペインの左の帯は、直している間だけ描く（下半分だけ線が太く見えていた）。左の表の横のスクロールバーは、溝を 4 画素手前で止める。
- 配色：125 の組み込みの配色すべてで比を測った（使い捨ての試験で、残していない）。`border` と `grid` は最小 2.03（evening）で、列の罫線に紛れない。`gutter_text` と `border` は最小 1.56（tokyo-night-light）。配色の導出は変えていない。
- 試験：`divider_is_one_neutral_line_that_thickens_in_place_while_dragging`、`a_horizontal_bar_stops_short_of_the_divider_and_leaves_no_hole`、`pane_split` の 6 つを新しい太さに合わせた。
- 画面：Xvfb で明るい配色の左右・上下・ドラッグ中、Windows の exe（125%・暗い配色）で左右・ドラッグ中・離した後を PrintWindow で撮って見た。
- 指が乗ったときの色は Xvfb の画素で確かめた（github-light で `#85888A` → `#5C5F63`、太さは 1 画素のまま）。
- 確かめていないこと：Windows で指が乗ったときの色（窓へのメッセージでは、撮る前に指が離れた扱いになることがある）、マウスのカーソルの形、人の手の手応え、150%・200% の画面。

## 504. #1439 Windows の試験が検査規則の保存の画面で止まっていた（QLT-013）

- 起きたこと：#1428 で足した `check_rules_follow_header_names_into_reordered_tables` は、Windows では `:save-checks` が OS の「名前を付けて保存」を開き、答える人がいないまま待ち続けた。`make test-windows` は app の試験で終わらなくなっていた。#1428 から #1436 までの Windows の app の試験は、完了していない。#1437 の PR 本文の「`make test-windows` 成功」は誤りで、app 以外のクレートだけが成功していた。
- 直し方：試験の組み立てでは OS の画面を開かず、Linux と同じ「表の隣の既定の名前」を使う。期待する文言は画面の言語から作る（この機械の Windows は日本語で、英語の決め打ちでは落ちた）。製品の動きは変えていない。
- 結果：main `144a26c` にこの直しを当てた `make test-windows` が終了コード 0 で最後まで走った（app 308 件、application 941 件、core 437 件ほか、失敗 0）。
- 確かめていないこと：OS の画面から実際に規則を保存し、開く操作。

## 505. #1438 2ペインで操作中のペインを一目で分かるようにする（ADR 0050 の追記、ARC-011）

- 施主の指摘（2026-12-17）：フォーカスがあるペインがどちらか分かりにくい。違いは下端の ▶ と ▷ だけで、カーソルの枠・見出しと行番号の地・帯・スクロールの印・Basic の札は両側に同じ強さの強調色で出ていた。
- 決め方：製品デザイン・Windows の UI・色と視覚階層の 3 つの役のサブエージェントに、画面の画像 3 枚を別々に見せた。3 つとも「操作側には何も足さず、操作していない側から強調色を抜く」と答えた。枠で囲む案は細くした区切りと競い、全体を沈める案は値の見比べを損なうので採らなかった。
- 形：core の `Palette::at_rest` が配色を読み替える（カーソル → `gutter_text`、選んだ所 → 背景に字を 12% まで混ぜた無彩色、帯 → 背景）。`Document::client_commands` が操作していない側にだけ使う。色だけに頼らないよう、枠は 2 → 1 画素（100%）、モードの札は塗り → 枠だけ、▶ → ▷。足した行の番号は本文の字の色で見分ける。
- 試験：`every_builtin_theme_keeps_the_resting_pane_readable_without_its_accent`（125 配色で、選んだ所の上の字 4.5 以上、枠は背景・面・選んだ所のどれとも 3.0 以上、強調色が残らない、注意と検索の色は同じ）。`only_the_active_pane_carries_the_accent_colour`（切り替えると強調色の側が入れ替わる）。`make test-windows` は全件成功。
- 画面：Xvfb で左右（左・右が操作中）と上下、Windows の exe（125%・暗い配色）で左が操作中と、右のセルを押した後を撮って見た。
- 確かめていないこと：選んだセルが画面の外にあるときの分かりやすさ、操作していない側で広い範囲を選んだままのときの見え、人の手での使い心地。

## 506. #1442 操作の一覧の検索を自然な言葉に強くする（ARC-011）

- 施主の相談（2026-12-17）「パレットを維持しつつ使いやすくする」に、情報設計と操作・初心者の 2 つの役のサブエージェントが答えた案のうち、一覧の形を変えない部分。
- 形：問いの全体に合う操作を今までの順で先に出し、その後に、空白（全角も）で区切った語がどれも合う操作を足す。表示の言語が何でも英語の名前で当たり、表示の言語での一致より下に置く。`:` で始まる問いと、表の問い合わせに変わる語には足さない。言い換えに「比較」「分割解除」「名前をつけて」を足した。
- 日本語の表示での件数：`split side`・`side`・`比較`・`分割解除`・`名前をつけて`・`行 消す` は、どれも 0 件から、目的の操作が先頭に出るようになった。
- 試験：`natural_words_find_commands`・`english_only_matches_rank_below_the_display_language`・`syntax_queries_are_not_split_into_words`・`every_shown_name_keeps_its_place_in_every_language`（6 言語の全操作で、今までの結果と順が先頭にそのまま残る）。`make test-windows` は終了コード 0（application 945 件、app 309 件）。
- 画面：Windows の exe で F1 から「行 消す」と「比較」を打って撮って見た。
- 残り：日本語の「表示言語を選ぶ (Language)…」は、名前をそのまま全部打つと今も当たらない（この変更の前から）。空の一覧の形は施主の判断を待つ。

## 507. #1443 壊れた行の直し中に引用符の誤りと次の行への影響を示す（#1408 の1段目、OPEN-15・VALD-01、ADR 0038 の追記）

- 前の動き：直した字の引用符が閉じていなくても、下見は普通の列数だけを出していた。直している間は行の番号も消えていた。
- 形：見出しに、行の番号・引用符の誤り・切り直した形・保存したときの動きを並べる。誤りは問題の一覧と同じ規則（`RowShape`・`trails_closing_quote`）で判じ、別の切り方は作らない。幅が足りなければ保存したときの動き、切り直した形の順に落とす。引用符の誤りが無いときは、注意の理由になるセルの数を行の番号より優先して残す。
- 実際の動き（試験で確かめてから文言にした）：普通の行を閉じない引用符のまま保存すると、直した字の終わりで閉じ、セル内改行のある次の行を含むほかのバイトは変わらない（`raw_record_preview_unclosed_edit_closes_at_its_end_and_keeps_the_next_row`。取り消し 1 回で戻り、やめれば履歴は増えない）。ファイルの終わりまで続いていた行は 1 セルのまま終わりで閉じる（`raw_record_preview_unclosed_source_to_the_end_stays_one_row`）。文字として読む方言では字のまま保存する（`raw_record_preview_literal_unclosed_quote_is_saved_as_a_character`）。
- 試験：`raw_record_preview_` の 7 件。`make test-windows` は終了コード 0（application 952 件、app 309 件）。
- 画面：Windows の exe（125%）で短い行を開き、`,"abc` を打って、幅 1100 と 640 で撮って見た。
- 残り：幅 1100 では「保存時に末尾で閉じる（次の行は変わらない）」が入らず、省かれる。前後の行を本文の側に出す次の段で置き場所を決める。前後の行の原文、物理行の番号も #1408 に残る。中国語・韓国語・スペイン語の文言は母語の人に見てもらっていない。

## 508. #1446 壊れた行の直し中に前後の行の原文とファイルの行番号を示す（#1408 の2段目、OPEN-15・VALD-01、ADR 0038 の追記）

- 形：元の行を直している間だけ、詳細ペインの本文の下の端に、前の行と次の行の原文（読むだけ・1 行ずつ）と、保存したときの動きを置く。本文の場所を優先し、足りなければ前の行、次の行の順に省く。描画とマウスの当たり判定は同じ配置を使う。
- ファイルの行番号：表の行番号と物理的な行が違うとき、または 1 行が複数の物理行にわたるときだけ、見出しに「（ファイルの n 行目）」を付ける。改行は CRLF を 1 つと数え、UTF-16 は 2 バイトの単位で見る。前の改行を数えるために読むのは先頭から 16 MiB までで、それより後ろで始まる行には付けない。
- 読むのは編集欄を開くときの 1 回だけ（直す行と前後を 1 つの範囲で読む）。隣の行が切り詰めか復号できないときも、直す操作は止めない。
- 試験：`raw_record_context_` の一群（先頭・中ほど・終わりの行、セル内改行のある隣、読めない隣、高いペインと低いペイン、下の欄を押しても動かないこと、LF・CRLF・UTF-16 の行番号、上限）。`make test-windows` は終了コード 0（application 962 件、app 313 件）。
- 画面：Windows の exe（125%）で、上にセル内改行のある表の 6 行目を開いた。「6 行目（ファイルの 7 行目）」と前後の行が出て、引用符を閉じ忘れると「保存時に末尾で閉じる（次の行は変わらない）」が幅 1100 でも 640 でも見えた。第507節の残りはこれで消えた。下の欄を押しても編集の位置は変わらなかった。
- 確かめていないこと：本文から下の欄へ引きずる選択の手触り、日本語と英語のほかの文言の母語の人の確認。

## 509. #1448 操作の一覧の最初の画面をよく使う操作と分類にする（施主の承認 2026-12-17）

- 形：何も打っていない一覧は、最近使った操作（3 件まで）、よく使う 7 件、分類 8 行（操作の数と ›）。分類を選ぶと、その操作だけの段へ進む。「戻る」・Esc・空欄の Backspace で最初の画面へ戻り、入った分類を選んだままにする。
- 打てば、どちらの段でも全部の操作から今までと同じ結果と順で探す。分類の中で打っているときの Esc も、閉じずに最初の画面へ戻る。
- 一度に見せる行は、打っていない一覧で 17 行まで、検索の結果は 10 行、試す段は 6 行のまま。低い窓では減る。
- 試験：どの操作もちょうど 1 つの分類にあること、3 通りの戻り方を 8 分類の全部で、押して入って押して戻ること、分類の中の検索が最初の画面と同じこと、行の数、F1 から分類を通って操作が動くこと。全部を並べる一覧を固定していた試験は、新しい形に置き換えた。`make test-windows` は終了コード 0（application 969 件、app 314 件）。
- 画面：Windows の exe（125%・1100×800）で、最初の画面が送らずに収まること、ヘルプへの出入り、「行 消す」の検索を見た。
- 確かめていないこと：施主の試用、中国語・韓国語・スペイン語の母語の人の確認。

## 510. #1449 検査の件数を全体・正常・要確認で照合できるようにする（#1409 の1段目、VALD-01）

- 形：検査の結果を出している間の状態の行に「6 行を検査 · 正常 3」を出す。ほかの条件で絞ったときは「全 6 行のうち 4 行を検査 · 正常 2」。要確認の行の数は、今までの「前回の検査 n」。
- 数え方：検査の 1 回の走査の中で、渡された行・検査した行・違反のあった行を数える（`CheckTally`）。追加の走査も、規則の追加の評価もしない。見出しの行は数えない。数は検査した時点のもので、直した後は `:recheck` で数え直す。
- 試験：`row_query_check_scope_counts_rows_examined_inside_other_filters` で、条件の 3 つの並びと、1 行に違反が 2 つある場合について、全体 ＝ 対象外 ＋ 正常 ＋ 要確認 と、要確認の数が一覧の行の数と同じことを固定した。`make test-windows` は終了コード 0（application 962 件、app 313 件。第509節の変更を合わせる前）。合わせた後は Linux の全試験と lint が成功。
- 画面：Windows の exe で 6 行の表を検査し、全部の検査（正常 3・要確認 3）と、区分で絞った検査（6 行のうち 4 行・正常 2・要確認 2）の数が手で数えた数と合った。
- 確かめていないこと：幅の狭い窓での見え方、日本語と英語のほかの文言の母語の人の確認。

## 511. #1452 検査の結果を正常な行と要確認の行の2つのファイルに書き出す（#1409 の2段目、ADR 0053）

- 形：検査の結果を出している間に、操作の一覧の「検査の結果を2つのファイルに書き出す…」（`:check-split`）を選ぶ。書く時点の表で数え、「全体 ＝ 対象外 ＋ 正常 ＋ 要確認」と 2 つのファイルの名前を見せ、Enter で書く。書くときに数え直し、確認した件数と違えば何も書かずに確認し直す。
- 保存：`store::pair_saving::save_pair`。両方の一時ファイルを書いて同期し、原本の変化・取り消し・両方の保存先が無いことを確かめてから、要確認、正常の順に名前を付ける。名前を付ける一歩は `saving::name_created` にまとめ、別名保存と同じ経路にした（CNF-015 の許可の表は変えていない）。
- 試験（store）：両方ができること、どちらの保存先があっても元の中身のまま、書いている間に保存先ができた場合、取り消しと書き込みの失敗で一時ファイルも残らないこと、原本の変化、2 つ目に名前を付けられないとき 1 つ目を残して未完了と知らせること。
- 試験（application・app）：1 行に複数の違反、対象外、一意の規則、足した行と直した行、セルの過不足、0 行の区分、読めないバイトの拒否、Shift_JIS の原本からの 2 つのファイルの中身の一致、件数が変わったときの確認のし直し。
- 見つけて直したこと：(1) 画面に保存先の全部の道筋を出していて、ファイルの名前と「何も書いていません」が右端で切れた。名前だけを出し、元のファイルと同じフォルダであることを文にした。(2) Windows の試験で 7 件が落ちた。3 件は、知らせる道筋が `\\?\` で始まる内部の形になる製品の誤りで、渡された道筋を返すようにした。4 件は、試験が英語の画面を前提にしていた誤り。
- 検証：lint・lint-windows・conformance・doc-check と Linux の全試験、`make test-windows` が終了コード 0（application 976 件、store 31 件、app 318 件）。
- 画面：Windows の exe で Shift_JIS の 6 行の表を、区分の絞り込み・一意・必須と数値の規則で検査して書き出した。件数は 6 ＝ 2 ＋ 2 ＋ 2。2 つの規則に違反した行が 1 行にまとまり、余分なセルのある正常な行もそのまま書かれ、元のファイルは 1 バイトも変わらなかった。もう一度書き出すと「既にあります。何も書いていません」で止まった。
- 操作の一覧の検索：英数字の混じった日本語の問い（「検査の結果を2つ」）も名前と照らすようにした。
- 制限：読めないバイトが 1 つでもある表は、推し量らずに全体を断る。正常な行のファイルの行の終わりは、元の表でいちばん多い形にそろう。
- 確かめていないこと：実際のディスクが書いている途中でいっぱいになる場合、大きいファイルでの所要時間、日本語と英語のほかの文言の母語の人の確認。

## 512. #1456 出力の記録に使う SHA-256 と記録の形（#1410 の1段目、ADR 0054）

- 形：`core::sha256::Sha256`。塊に分けて渡せる純関数で、依存は増やしていない。まだ製品の操作からは呼ばない（次の段で記録に使う）。
- 試験：FIPS 180-4 の例（空・1 塊・2 塊・100 万文字）、0〜200 バイトの全部の長さ（Python の `hashlib` と一致）、1〜200 バイトずつの分け方で値が変わらないこと。
- ほかの道具との一致：無作為の 512 MiB のファイル 2 つで、`sha256sum` と同じ値。
- 速さ：同じ 512 MiB を 64 KiB ずつ読んで、自前 4.02・4.84・4.65 秒、`sha256sum` 3.65 秒（WSL2・ほかのセッションの負荷あり・ページキャッシュに載せた後）。語の並びを毎段ずらす最初の形は 5.08・4.94・5.01 秒だったので、64 語へ先に広げる形にした。
- 検証：lint・lint-windows・doc-check・conformance と core の全試験が成功。`make test-windows` は、この段では走らせていない（Windows に固有の経路が無い。次の段で合わせて走らせる）。

## 513. #1454 2つのファイルへの書き出しで正常と要確認の金額を単位ごとに集計する（#1409 の3段目、ADR 0053 の追記）

- 形：`:check-split sum 4 by 3; sum 5`。確認と完了の画面に、列・単位ごとの 1 行で、正常と要確認の合計・集計した件数・除外した件数を出す。2 つのファイルの中身は変わらない。指定しなければ集計しない。
- 単位：`by` の列の値と、値に書かれた通貨の印（円・ドル・印なし）の組で分ける。印の読み取り `currency_mark` は `read_number` と同じ外し方を共有し、受け付ける形の全部で食い違わないことを試験で固定した。
- 試験：1 行に複数の違反、空・セルなし・数でない値、▲・括弧・小数の桁違い、桁あふれ、単位の空欄、単位 20 種類と 21 種類、対象外の行、件数が同じで金額だけ変わったときの確認のし直し、誤った列の指定、集計の有無で 2 つのファイルが同じこと。
- 検証：main に載せた後に `make lint lint-windows conformance doc-check` と `make test-windows` が終了コード 0（core 444 件、application 986 件、store 31 件、app 321 件）。第512節の SHA-256 の試験も Windows で成功した。
- 画面：Windows の exe で Shift_JIS の 8 行の表を集計し、手計算と合った（JPY 900・USD 10.75・単位なし 900・JPY の「500円」500、数量 7 と 5.5、除外の件数）。存在しない列は「9 列目はありません。列は 1…5」。
- 決めたこと：単位の列が JPY でも、値に「円」が付いたものは印なしと別の行になる（推し量って 1 つにしない）。`$1円` のように食い違う印は、頭の印を採る。
- 確かめていないこと：列の多い集計で画面を送る手応え、日本語と英語のほかの文言の母語の人の確認。

## 514. #1459 検査の結果の書き出しに実行の記録のファイルを付ける（#1410 の2段目、ADR 0054）

- 形：`:check-split record`（`sum` と並べられる）のときだけ、`名前.run.csv` を 3 つ目のファイルとして作る。項目の順と名前、理由の固定の名前は ADR 0054 の追記。指定が無ければ、書くものも仕事も今までと同じ。
- 保存：要確認と正常の一時ファイルを書き、実際に書いたバイト列の大きさと SHA-256 から記録を作って 3 つ目の一時ファイルに書く。原本の変化・取り消し・3 つの保存先を確かめてから、要確認・正常・記録の順に名前を付ける。記録があれば、ほかの 2 つもできている。`fs::rename` は `saving::name_created` の 1 か所のまま。
- 試験：Shift_JIS の原本からの記録の全文の一致、ディスク上のファイルから別に計算した SHA-256 との一致、未保存の編集の有無、フォルダの名前と無関係のセルの値が入らないこと、`run.csv` が既にあるとき、3 つの名前のそれぞれで失敗したとき、ハッシュの途中と書き込みの取り消し、`record` の書き方の誤り。
- 集計の指定（`totals,sum 4 by 3`）も記録に書く。次の段で、同じ集計をやり直して比べるため。画面と実ファイルの確認は、この行を足す前の形で行った。
- 見つけて直したこと：確認の画面の「記録する条件」が右端で切れ、記録へ入る文を全部は確かめられなかった。節の区切りで折り返し、つなげると元の文に戻ることを試験で固定した。
- 検証：lint・lint-windows・conformance・doc-check と、core・application・store・app の全試験、`make test-windows` が終了コード 0（core 445 件、application 990 件、store 35 件、app 327 件）。
- 画面と実ファイル：Windows の exe で 8 行の Shift_JIS の表を書き出し、記録の 3 つの SHA-256 と大きさが `sha256sum` と `stat` の値に一致した。元のファイルは変わらなかった。
- 確かめていないこと：大きいファイルでの所要時間（第512節の速さなら 1 GiB で 10 秒ほど増える見込み）、日本語と英語のほかの文言の母語の人の確認。

## 515. #1455 円とドルの印が混ざった合計を知らせる（VIEW-14・CALC）

- 起きていたこと：`¥100`・`$100`・`50` を選ぶと、印を外して 250 と足し、単位が違うことを言わなかった。
- 直し：数と読んだ値に円の印（¥・￥・円）とドルの印の両方があれば、状態の行では合計の前に、`:calc` と列の要約では集計と並べて「⚠ 円とドルが混ざっています」と出す。合計の値と数の読み方は変えない。印なしの数は円ともドルともみなさないので、印なしと片方だけの混ざりは知らせない。
- 実装：`SelectionStats` に印の有無を足した。型の大きさの lint（`large_enum_variant`）に当たったので、件数を数と数でない値の和から求める形にして欄を 1 つ減らした。閾値は変えていない。
- 試験：両方・片方だけ・印なし・数と読めない `¥abc`、状態の行の全文。lint・lint-windows・conformance・doc-check、Linux の全試験（core 445 件、application 992 件、app 325 件）、`make test-windows` が終了コード 0。
- 画面：Windows の exe で、選んだ範囲の状態の行と `:calc sum 2` を見た。列の要約の画面は見ていない。

## 516. #1461 前の実行の記録と、今の表を同じ条件で調べ直した結果を比べる（#1410 の3段目、ADR 0054 の決定 7）

- 形：操作の一覧の「前の実行の記録と比べる…」（`:check-compare`）で `名前.run.csv` を選ぶ。記録の条件と集計の指定で今の表を裏で数え直し、判定の文と、違う項目だけを「前 → 今」で並べる。何も書かず、表と画面の検査を変えない。
- 判定：同じ・元のファイルが変わった・未保存の編集のせいかもしれない（前・今・両方）・同じ入力と条件なのに違う（両方のアプリの版を出す）。出力のファイルの大きさと SHA-256 は、書かずには求められないので比べない。
- 一つの道：書くときと比べるときの項目は、どちらも `RunRecord::entries` で作る。
- 断るもの：記録でない・壊れた・知らない版・大きすぎる・読めない記録、今の表に当てられない条件、読めないバイトのある表、取り消し、外での変化、ファイルの無い表。それぞれ別の文。
- 試験：判定の全部、書いた直後の記録が「同じ」になること、フォルダの中身が変わらないこと、見出しと単位の値に `:`・`]`・`=`・カンマがあるとき、単位の増減、断る場合の全部。`make test-windows` は終了コード 0（application 1003 件、app 334 件）。
- 画面：Windows の exe で、OS のファイルの選択画面から記録を選んだ。書いた直後は「結果は前と同じです」。アプリの外で元のファイルを直して開き直すと「元のファイルが変わっています」となり、行数 6 → 7、正常 4 → 6、要確認 2 → 1、JPY の合計 900 → 1600 が手計算と合った。
- 見つけて直したこと：画面に検査が無いときにも「画面の検査ではなく、記録の条件で比べました」と出ていた。違う検査が画面にあるときだけ出す。直した後は lint・conformance・doc-check と application・app の全試験を通した（Windows の試験は直す前の結果）。
- 確かめていないこと：大きいファイルでの所要時間、日本語と英語のほかの文言の母語の人の確認。

## 517. #1411 集計の列ごとの計算規則（丸め・単位の換算・空欄と測定不能、ADR 0055 の決定 1）

- 形：`sum` の節に `round 桁 half|down|up each|total`、`rate 単位=率,… to 単位`、`unmeasured 語,…`、`blank zero` を続ける。規則の無い節の結果・画面・記録のバイト列は今までと同じ。
- 一つの道：節を読むのは `SumColumn` だけ。丸めは core の `Ratio`、数の読みは `read_number` で、新しい読み方や丸め方は足していない。
- 試験：行ごとと合計の後の丸めの差（負の数・ちょうど半分・10 桁・-2 桁）、換算が丸めより先、率の無い単位、円とドル、空欄・セル無し・測定不能・読めない値・実測の 0、平均の分母、桁あふれ、断る指定の全部、記録を書いて比べると「同じ」。lint・lint-windows・conformance・doc-check、Linux の全試験、`make test-windows`（core 446 件、application 1019 件、app 335 件）が終了コード 0。
- 別の計算との突き合わせ：3,000 行（単位 5 種、`▲` の負の数、`.5` の端数、空欄・ND・不明・0 を混ぜた）の Shift_JIS の表を作り、Python の `decimal` で求めた合計と件数を、Windows の exe が書いた実行の記録と比べた。行ごとの四捨五入の 6 つの合計（ケース 155,625、本 125,114、箱 151,577、個 154,628、単位なし 141,634、要確認 666）と、`箱=12,ケース=240.5 to 個` の換算（個 3,816,238.5 と要確認 9,620、率の無い本 15,749、単位なし 14,286）、使った・ゼロ・空欄・測定不能・読めない件数が全部一致した。
- 画面：同じ exe の確認の画面に規則の文と内訳が出て、その記録との比較は「結果は前と同じです」。
- 確かめていないこと：大きいファイルでの所要時間、日本語と英語のほかの文言の母語の人の確認。

## 518. #1407 版付きの手順を保存し、翌月の表に確かめてから当てる（AUTO-01・AUTO-02、ADR 0052）

- 形：`:recipe-save 道筋` で、式の列・検査・絞り込み・並べ替え・列の並べ方・照合・書き出しを `.nlrecipe` に書く。`:recipe-load 道筋` の 1 回目の Enter は、段階ごとの命令・列の対応・件数・出力の予定を示すだけで、2 回目で当てる。出力は命令を欄に入れるだけで、ファイルは書かない。
- 翌月の表（Windows の exe・Shift_JIS・500 行）：列が「伝票・取引先・通貨・金額」の表で検査と `sum 4 by 3 round -2 half each; record` を実行して手順を保存し、列が「金額・通貨・伝票・取引先」の表に当てた。件数・違反・合計・除外が列の番号を除いて全部一致し、正常な行 441 行も値が全部一致した。合計（JPY 99,800・USD 93,400）は Python の `decimal` の計算とも一致した。
- 画面を見て直したこと：
  - 保存した手順から計算の規則（ADR 0055）が黙って落ちていた。規則も書き、同じ読み方で確かめる（`procedure_keeps_the_calculation_rules_of_a_split_output`）。
  - 当てた結果が、前の絞り込み・隠した行・列の選び方に左右された。表示を戻してから当て、戻すことを先に知らせる（`procedure_result_does_not_depend_on_the_display_before_it`）。
  - 1 行目が右端で切れていた。件数が出力の段階の下に出ていた。保存するものが無いときの文が分かりにくかった。
- 試験：列の順を変えた表で手の操作と出力のバイト列と除外件数が同じ、断る場合に `content_revision` と表示が変わらない、途中の取消と失敗で当てる前に戻る、Ctrl+Z 1 回で式の列が消える、式の列を後の段階が使う。lint・lint-windows・conformance・doc-check、Linux の全試験、`make test-windows`（core 446 件、application 1022 件、app 343 件）が終了コード 0。
- OS の画面：操作の一覧から、保存する名前と読み込むファイルを選ぶ画面を通した。
- 確かめていないこと：Windows の画面での照合と式の段階（試験では確かめた）、大きいファイルでの所要時間、日本語と英語のほかの文言の母語の人の確認。

## 519. #1412 複数の列でまとめて集計し、組の明細へ移って戻る（STAT-04・STAT-09、ADR 0055 の決定 2）

- 形：`:group by 2, 3 month; sum 5 …` で、1〜8 列の組ごとに行数・合計・平均・除外の内訳を箱に並べる。組で Enter を押すとその組の行だけを表に出し、Esc で元の表示・位置・箱の同じ組に戻る。確認の後に `名前.group.csv` を新しく作る。
- 一つの道：組の値は core の `GroupKey::of` だけが決め、集計と明細の絞り込みの両方が使う。`sum` の節は `:check-split` と同じ `SumColumn`。
- 画面を見て見つけて直したこと：並べ替えた表から明細を開くと、行数だけが合い、違う組の行が並んだ。表示の順の番目を保存順の位置として扱っていた。位置に戻す 1 か所（`EncodingSnapshot::saved_position`）を足し、明細は表示の順のまま並べる。並べ替え・絞り込みの 3 通りと全部の組で、明細の数え直しが同じになることを試験にした（`detail_of_a_sorted_or_filtered_table_shows_the_rows_of_that_group`）。
- 別の計算との突き合わせ：2,000 行の Shift_JIS の表（取引先の `001` と `1`・空欄、日付の空欄と「未定」、金額の空欄・ND・0・負の数・端数）を、Windows の exe で取引先と月の 25 組にまとめて書き出した。行数・使った件数・ゼロ・空欄・測定不能・合計・平均が、全部の組で Python の `decimal` の計算と一致した。
- 試験：取引先＋月＋税区分、倉庫＋SKU＋ロット、実験条件＋測定日の 3 例、対象が無いとき、上限を超えたとき、取消、編集した後の数え直し、置き換えないこと。lint・lint-windows・conformance・doc-check、Linux の core・application・app の試験、`make test-windows` が終了コード 0（core 448 件、application 1024 件、app 357 件）。
- 確かめていないこと：組の数が上限（10,000）に近いときと大きいファイルでの所要時間、日本語と英語のほかの文言の母語の人の確認。

## 520. #1468 グループ集計の進み具合と、断る文の折り返し（STAT-04）

- 見つけたこと：300 万行（109 MB）・9,600 組の表で、数えている間は「… Esc」だけが出て進んでいるか分からなかった。上限を超えたときなどの文が、箱の右端で切れていた。
- 直し：数えている間と明細を集めている間は、絞り込みと同じ形で見た行の数を出す。文だけの箱は `sentence` の 1 か所で折り返す。折り返しは、空白が行の後ろ半分にあるときだけ空白で折る（「組が 10,000」だけの行が残った）。
- 参考の時間（Windows の exe・ほかの作業で CPU 使用率 100% の中で 1 回ずつ）：プロセスの CPU 時間の増分は、7 組の `:group by 4; sum 5` で約 8 秒、9,600 組の `:group by 2, 3 month; sum 5` で約 17 秒。使ったメモリの最大は 79 MB。負荷の無い機械での時間とほかの道具との比較は測っていない。

## 521. #1410 実行の記録に手順の版と計算式を残し、前との違いを説明する（ADR 0054 の決定 9）

- 形：手順を当てた表の記録に `recipe_name`・`recipe_version`・`recipe_sha256`・`recipe_changed_after`、式の列ごとに `formula[番号:列の名前]` を書く（記録の版 3）。どちらも無い記録は、版 1・2 のバイト列のまま。
- 一つの道：書くときと比べるときの項目は、今までどおり `RunRecord::entries` だけで作る。当てた手順の印は表の履歴が持ち、当てた手を戻すと書かない。
- 試験：当てた直後の比較が「同じ」、当てた後の編集、戻す・やり直す、失敗した適用、式の変更、`:`・`]`・`=`・カンマのある名前と同じ名前、確認の画面で 1 文字も省かないこと。lint・lint-windows・conformance・doc-check、Linux の core 448・application 1031・app 358・store 36 件、`make test-windows` が終了コード 0。
- 画面と実ファイル（Windows の exe・500 行の Shift_JIS）：`ROUNDDOWN([金額]*1.1, 0)` の列を作る手順を当て、記録を書いた。手順と元のファイルの SHA-256 は `sha256sum` の値に、4 つの合計（JPY 109,299 と 3,763、USD 102,989 と 11,531）は Python の `decimal` の計算に一致した。率だけが 1.08 の手順を当てて前の記録と比べると「結果の作り方（手順か計算式）が前と違います」と出て、手順の名前・SHA-256・式・合計が「前 → 今」で並んだ。
- 残る限界：式の列を戻してやり直すと、検査を当て直すまで「当てた後の変更」が「あり」になる（ADR 0054 の追記）。日本語と英語のほかの文言は母語の人の確認をしていない。大きいファイルでの所要時間は測っていない。

## 522. #1471 1.7.0 の配布候補（ADR 0032・0035、QLT-013）

- 中身：機能は `a451654` まで。ロードマップで 1.7.0・1.8.0・1.9.0 に分けていた範囲（#1406〜#1412）を、1.7.0 としてまとめる。Cargo.toml と Cargo.lock の版のほかに、製品のコードの変更は無い。
- 包み：`make msix-check`（28 例と引数 2 例、1.7.0 → 1.7.99.0）、`tools/dist.sh`、`tools/msix.sh` が成功。ZIP の 11 ファイルと MSIX の中身を元のファイルと照合し、MSIX の 18 項目のブロックマップを計算し直して一致した。2 つの包みの exe は同じ。初回の照合は、自作の検査がブロックマップの `FileHash` をブロックと数えて落ちた。XML として読み直して確かめた。

| 候補 | SHA-256 |
|---|---|
| `out/msix/NeNeLedger_1.7.99.0_x64.msix` | `71b4f420a44375eff18f2318dcb9ddae7ae1d169645a7d71cfd3a0c112a18638` |
| `dist/nene-ledger-1.7.0-windows-x86_64.zip` | `28e0527d7c97a0fa349ca9c75281ee1c466fe964a129337df9fd6532931faaf4` |
| 両方の `nene-ledger.exe` | `6ea8902122f7b82363de9af13a16b4f86e4b612b7f4180ed7aae7b34763726b7` |

- Windows：ZIP を展開した exe を専用の設定の場所で起動し、アプリ情報の 1.7.0 と、見本の `keep-values.csv` の保存前の確認（出力 18 行・変更 0）を見た。見本のハッシュは前後で同じ。
- 掲載画像：同じ exe を、言語ごとに分けた設定の場所で起動し、6 言語の各 4 枚を撮って目で確かめた。1.5.0 の画像は、今と違う太い境界線を写していたので全部差し替える。画面の集計（12 組、北町書房 2026-10 の 11 件 182,900、青葉商店 2026-10 の 17 件 385,600、担当ごとの 1,230,800 と 1,112,100）は Python の計算と一致した。利用者の設定ファイルのハッシュは前後で同じ。
- 掲載文：6 言語の機能の数（20 以下）と長さ（200 字以下）を検査した。英語とスペイン語で手順を recipe・receta と書いていたのを、画面の語（procedure・procedimiento）に合わせた。
- 試験：lint・lint-windows・conformance・doc-check、Linux の core 448・application 1031・app 358・store 36 件、`make test-windows`（core 448・application 1031・app 360 件）が終了コード 0。
- 施主の試用：2026-12-18、`a451654` の exe（版の表示は 1.6.0）を実機で使い、問題なしとの返事を受けた。
- していないこと：WACK（管理者権限が要る）、Store 版からの更新、倍率 150%・200%、大きなファイルでの手順と記録の所要時間、日本語以外の文言の母語の人の確認。提出・公開・タグ作成は含めない。

## 523. #1467 手順にグループ集計の段を足す（ADR 0052 の追記・AUTO-01・STAT-04）

- 形：`step output group by "取引先", "日付" month, "税区分"; sum "金額" round 0 half total`。当てると欄に、今の表の列の番号にした `:group by …` が入る。保存は最後に始めた `:group` から作る。
- 試験（app `a_saved_group_step_on_reordered_columns_writes_the_same_file`）：7 行の取引の表で `:filter 4 num >= 100` の後に手で `:group` を数えて `名前.group.csv` を書き、その画面を手順に保存した。列を「日付・金額・取引先・税区分」に並べ替えた表に当てると、欄は `:group by 3, 1 month, 4; sum 2 round 0 half total` になり、そこから書いたファイルは手で書いたものとバイト列で同じだった（範囲は `shown_rows,5,7`）。原本は変わらない。
- 試験（application `group_steps_name_their_keys_and_reuse_the_sum_clauses`）：引用符・カンマのある見出しと見方の読み書きが往復で同じ字になり、番号の列・知らない見方・`by` の無い形・9 列・欠けた丸め・番号の単位・出力の 2 つ目を断る。
- 検査：lint・lint-windows・conformance と、Linux の application 1032・app 359 件が成功。`tools/windows-tests.sh group_ procedure recipe` で Windows の app 26・application 13 件が成功。
- していないこと：画面での手の操作の確認、大きなファイルでの所要時間。

## 524. #1474 文言の表の外の日本語の文字列の洗い出し（LANG-01）

- 方法：`python3 -I tools/cjk-literals.py .`。製品のコード（試験・行の注を除く全クレート）で、core の `wording*` の外にある、かな・漢字を含む文字列リテラルを一覧する。
- 結果（main `3db5bf1`）：27 ファイル・424 個。内訳は `#[expect]` の理由（`RS-010: …`）、操作の一覧を読みがなと別名で探す語（`command_id` 271・`key_guide` 18・`palette_search` 19・`romaji` 33）、字形の探り（「国」・半角カナの表）、言語の自称（`language.rs`）、利用者が選ぶ日付の形（`date_style` の `年月日`）。どれも表示言語で替わる画面の文言ではない。
- 見つけたもの：`core::split_kind::SplitKind::name()`（「文字どおり」「正規表現」「固定幅」）はどこからも呼ばれていなかった（名前を変えて `cargo check --workspace --all-targets` が通ることで確かめた）。画面は `Word::Split` で 6 言語に訳している。消した後は 26 ファイル・421 個。
- 検査：lint・lint-windows・conformance、core 448 件。
- 限界：ASCII だけの英語の固定の文（`format!` で組んだ文など）は、この方法では見つからない。画面を 6 言語で全部見た確認ではないので、LANG-01 の状態は変えない。

## 525. #1476 式の列の上限を超える表で、手順の確かめが通り当てるときに理由なく止まった（ADR 0052 の決定 5）

- 見つけた経緯：1.7.0 の大きいファイルでの所要時間を測る一時の計測（release の試験の実行ファイル・実際の Viewer と裏の仕事）。本文 100,000 行の表に式の段を含む手順を当てると、1 回目の Enter は「全 100000 行に列を足します」と通り、2 回目は「段階 1 で止めました: 表に当てられませんでした」とだけ出た。式の列の上限（見出しを含めて 100,000 行）を確かめが見ていなかった。
- 直し：上限の判定を `Document::column_lines_over_limit` の 1 か所にし、式の列を足す道（`column_span`）と `ProcedurePlan` の式の段が使う。断る理由 `FormulaRows`（6 言語）は、状態の行と同じ上限の文（`status_line::formula_limit`）を中に入れる。
- 試験（app `a_formula_step_over_the_row_limit_is_refused_when_checked`）：本文 100,000 行で段階 1・`FormulaRows` で断り、表の版・行の条件・列の数が変わらない。本文 99,999 行（見出しを含めて 100,000 行）には当てられ、列が 3 になる。直しを外すと、この試験は確かめが通って落ちることを確かめた。
- 検査：lint・lint-windows・conformance、Linux の core 448・application 1032・app 360 件。`tools/windows-tests.sh procedure formula_limit status_line` で Windows の app 12・application 38 件。
- 同じ計測で分かったこと（不具合ではない）：検査の段と `group` の段を同じ手順に書くと、数えるのは要確認の行だけ（ADR 0052 の追記 24）。

## 526. #1480 行の条件で 0 行になる表で、手順の列の並べ方の段が理由なく止まった（ADR 0052 の追記 25）

- 見つけた経緯：#1476 と同じ「確かめは通り、当てるときに止まる」形を探した。当てる途中で止まり得る所（式の列・行の条件・列の並べ方・照合）と、確かめが見る条件を比べ、`Document::select_template` が表示の行が 0 行のときに断ることに当たった。5 行の表に「`filter "amount" num >= 999999` → `template "date","amount"`」を当てて再現した。1 回目の Enter は「0 行を表示・5 行を除外」で通り、2 回目は「段階 2 で止めました: 表に当てられませんでした」とだけ出た。
- 直し：列の並べ方の段で止めるとき、表示している行が 0 行なら理由 `NoRowsLeft`（6 言語）を示す。表は今までどおり当てる前に戻す。手の `:template` の振る舞いは変えない。
- 試験（app `a_template_step_after_no_rows_says_why_it_stopped`）：確かめの件数の行、止めた文、表の版・行の条件・列の並べ方・列の数が当てる前と同じこと。直しを外すと落ちることを確かめた。
- 検査：lint・lint-windows・conformance、Linux の core 448・app 361 件。`tools/windows-tests.sh procedure` で Windows の app 13 件。
- 比べて食い違いが無かった所：式の列（索引の途中・読み取り専用・上限は確かめが断る。上限は #1476）、照合（隣の表が無ければ確かめが断る）、行の条件（確かめと同じ `RowQuery::parse_with_cp932` で読む）。

## 527. #1482 数え終える前にやめた `:group` を手順の出力にしない（ADR 0052 の追記 22）

- 見つけた経緯：1.7.0 の範囲（手順・2 つのファイル・実行の記録・グループ集計）を、別のエージェントに独立に読ませたレビュー。数と書くファイルを変える不具合は見つからなかった。計算の規則の往復と、式の列を組の列にした集計と明細の数え直しを、一時の試験で確かめた。低い指摘 4 つは #1482 に書き、直さない 3 つは #1484 に分けた。
- 直し：`:group` を「最後の出力」として覚えるのを、数え始めたときから数え終えたとき（`GroupTask::counted_input`）に移した。#1467 で入れた振る舞い。
- 試験（app `only_a_finished_group_count_becomes_the_saved_output`）：数える途中の Esc の後は覚えず、数え終えた後は `group by "取引先", "日付" month, "税区分"; sum "金額"` を覚える。直しを外すと落ちることを確かめた。
- 検査：lint・lint-windows・conformance、Linux の app 362 件。`tools/windows-tests.sh group_` で Windows の app 16 件。
- 残した指摘（#1484）：`group.csv` の合計と平均が i128 の境の値でそろわない場合、単位の欄の字が重なる場合、手で書いた手順の `visible` の断りの文。どれも数や原本を変えない。

## 528. #1485 手で書いた手順の書き出しの行の範囲を、確かめの時点で断る（ADR 0052 の追記 26）

- 見つけた経緯：1.7.0 の独立レビューの低い指摘（#1484 の 3）。`step output csv … visible` を行の条件の段なしで書くと、確かめは通り、当てた後に欄の `:export` で汎用の ⚠ の行になった。`selection` も列の並べ方の段が無ければ同じ。
- 直し：`ProcedurePlan` の終わりの確かめで、`visible` に行の条件の段、`selection` に列の並べ方の段が無ければ、書き出しの段の番号と理由 `OutputScope`（6 言語）で断る。
- 試験（app `an_export_range_without_its_step_is_refused_when_checked`）：段の無い `visible`・式だけの `visible`・絞り込みだけの `selection` を断り、表を変えない。絞り込みのある `visible` は当てられ、欄に `:export csv utf-8 lf as-needed visible` が入る。直しを外すと落ちることを確かめた。
- 検査：lint・lint-windows・conformance、Linux の core 448・application 1032・app 363 件。`tools/windows-tests.sh procedure` で Windows の app 14 件。
- 作業中の失敗：6 言語の表に語を足すとき、前の語が複数行に折られた言語（英語・スペイン語、整形後の日本語・韓国語）で別の関数に差し込んで組み立てが落ちた。前の語の終わりを括弧で探す形にして入れ直した。

## 529. #1487 合計は出るのに平均が収まらないとき「なし」と出ていた（ADR 0055 の決定 6）

- 見つけた経緯：1.7.0 の独立レビューの低い指摘（#1484 の 1）を確かめた。`sum 1 round 0 half each` で `0.12345678901234567890123456789012345678` と `2` を数えると、合計は 2、丸める前の和は収まらず平均は無く、使った件数は 2。箱は平均を「なし」、`group.csv` は空にしていた。「なし」と空は使った件数が 0 のときの意味。
- 直し：平均として出すもの（値・なし・計算できない）を `SumTally::average_shown` の 1 か所で決め、箱（`group_page`）と書き出し（`group_csv`）が使う。
- 試験（application `an_average_that_does_not_fit_is_uncountable_not_absent`）：上の場合が「計算できない」、普通の平均が値、空欄だけが「なし」、規則なしで和が収まらないときは合計も平均も「計算できない」。
- 検査：lint・lint-windows・conformance、Linux の application 1033・app 363 件。`tools/windows-tests.sh sum_tally group_` で Windows の app 16・application 12 件。
- 起きる範囲：小数点以下 38 桁に近い値か、`i128` の境に近い値だけ。普通の金額では起きない。

## 530. #1489 隣を替えた後に前の照合を手順に保存しない（ADR 0052 の追記 27）

- 見つけた経緯：1.7.0 の 2 回目の独立レビュー（壊れた行の修復・記録の比べ・3 つのファイルの書き込み・照合を含む手順）。確かめた不具合は 2 つで、どちらも ok・review のファイルの中身と原本は変えない。もう 1 つ（同じ `sum` の節を 2 度書くと、書いた実行の記録を比べで読めない）は別の Issue。
- 直し：`last_match` に照合した隣の表のファイルを持たせ、保存（`prepare_recipe_save`）で隣が同じファイルのときだけ照合の段を書く。
- 試験（app `a_match_against_a_closed_other_table_is_not_saved`）：A と X で照合 → 保存に照合の段がある。X を閉じて Y を開く → 無い。X を開き直す → ある。直しを外すと落ちることを確かめた。
- 検査：lint・lint-windows・conformance、Linux の app 364 件。`tools/windows-tests.sh match procedure` で Windows の app 32 件。
- 2 回目のレビューが問題なしとしたもの：照合の段の左右（保存と読み込みで対称）、3 つのファイルの書き込み（順・既にあるファイルを置き換えない・失敗時の後片付け・原本の指紋）、確かめと書き込みの数の一致、修復した壊れた行の分け方、比べの判定。読んでいないもの：生の行の編集の画面、取り消し、名前を付けて保存をまたぐ `:check-split`、`MatchRule::load`、Windows だけの経路。

## 531. #1491 規則の無い同じ集計を 2 度書くと、比べで読めない実行の記録を書いた（ADR 0055 の追記）

- 見つけた経緯：1.7.0 の 2 回目の独立レビュー。`:check-split sum 2; sum 2; record` は通り、`a.run.csv` に `sum[2:金額::none:ok]` の組を 2 度書き、`:check-compare` は `RepeatedKey` で読まなかった（レビューの一時の試験で `RecordedEntries::parse` が `Err(RepeatedKey(..))` を返すことを確かめた）。書いた ok・review のファイルの中身は正しい。
- 直し：`CheckSplitCommand` の節を読む所で、規則の無い節の（列・`by` の列）が重なれば `SumRefusal::SameSum`（6 言語の語 `SameSum`）で断る。グループ集計の断りの文も同じ語を使う。
- 試験（application `the_same_plain_sum_twice_is_refused`）：`sum 2; sum 2`・`sum 4 by 3; sum 4 by 3` を断り、`sum 2; sum 2 by 3`・規則のある節の重なりは通す。
- 検査：lint・lint-windows・conformance、Linux の core 448・application 1034・app 364 件。`tools/windows-tests.sh check_split` で Windows の app 13・application 19 件。

## 532. #1495 1.7.0 の候補を main `a22c959` から作り直した

- `make msix` と `make dist`（Linux から mingw-w64 で release を組み、WSL の相互運用で Windows SDK の `makeappx.exe`）。包みの宣言の版は `1.7.99.0`。
- 包みから取り出した exe と ZIP の中の exe の SHA-256 が同じ（`64ad59c0…be38`）ことを確かめた。
- その exe を Windows で 2 行の CSV を指定して起こし、窓の題が `s.csv — NeNe Ledger` になり、閉じた後も CSV のバイト列が元のままであることを確かめた。止めたのは自分の起こした PID だけ。
- 確かめていないこと：WACK（管理者権限が要る）、包みのインストール、Store 版からの更新、施主の実機での操作。

## 533. #1497 列全体を選んでいるときの Ctrl+Shift+Insert は右に列を足す（ADR 0027・EDIT-03）

- 施主の問い「Ctrl+Shift+Insert って行だけ？」から。今までは列を選んでいても下に行を足し、右に列を足すキーが無かった（F1 の `:right N` だけ）。施主の返事「出来ることをどんどん進めて」を受けて入れた。
- 直し：新しい意図 `InsertAfterHere`（Ctrl++ の `InsertHere` と対）。X11 と Win32 のキーの対応を替え、`Document::insert_here` で列全体の選択なら右に列、そうでなければ下に行。パレットの「下に行を足す」は列を選んでいても行のまま。パレットの「右に列を足す」の横にもキー `Ctrl+Shift+Insert` を示す。
- 試験：application `control_shift_insert_adds_a_column_to_the_right_only_when_whole_columns_are_chosen`（セルなら下に行・列全体なら見出しが `a, , b, c`・パレットの意図は行のまま）、ui-x11 `counted_insert_shortcut_requires_both_modifiers`、ui-win32 `insert_below_requires_control_shift`。
- 検査：lint・lint-windows・conformance・doc-check、Linux の application 1035・ui-x11 77・app 364 件。`tools/windows-tests.sh insert control_ edit` で Windows の application 127・app 67・ui-win32 5 件。
- 関数が 60 行を超えた 3 か所（`common_intent`・`early_effect`・`start_edit`）は、手前の扱いを小さい関数に分けて直した。閾値は変えていない。
- 確かめていないこと：施主の実機でのキー（IME の変換中を含む）。

## 534. #1499 元の 1 行の直しで増えた列が、Ctrl+Z で戻しても表に残った（ADR 0038 の追記）

- 見つけた経緯：1.7.0 の 3 回目の独立レビュー（取り消し・Esc・確かめと書き込みの間の `:check-split`）。確かめた不具合 2 つのうちの 1 つ。`a,b` を元の 1 行で `a,b,x,y` に直して Ctrl+Z すると、値は戻るが表は 4 列のまま。続く `:check 4 required` と `:check-split` が、review のファイルに見出し `3,4` と理由 `4: Required field missing` を書いた。原本は変えない。
- 直し：`CellPatch` に増えた列の数（前・後）を持たせ（`with_widened`）、`commit_record` が幅を広げたら最初の行の手に付ける。戻す・やり直すとき（`record_width_taken`）に、今の列の数が後・前と同じなら列を外す・足す。
- 試験（application `raw_record_widening_undo_restores_the_column_count`）：直すと 4 列、戻すと 2 列で保存はバイト列が元のまま、やり直すと 4 列で `a,b,x,y`。直しを外すと落ちることを確かめた。
- 検査：lint・lint-windows・conformance、Linux の application 1036・app 364 件。`tools/windows-tests.sh raw_record record undo` で Windows の application 106・app 32 件。
- もう 1 つの指摘（手順を当てている途中に外での変更を検知すると、戻した表から「外で変わった」状態が消える・誤ったデータは書かない）は別の Issue。`:check-split` の確かめと書き込みの間は、パレットが保存・取り消し・編集を受け流し、2 度目の Enter で確かめ直すので問題なし（コードを読んだ判断）。

## 535. #1501 手順の途中で外での変更を検知したら、戻した表にも残す（ADR 0052 の追記 28）

- 見つけた経緯：1.7.0 の 3 回目の独立レビューの 2 つ目（重さは低い）。`stop_procedure` が当てる前の表（当て始めたときの複製）に戻すと、検知した外での変更（`outside`）が消えた。
- 直し：戻す前に外での変更があったなら、戻した後に `check_outside` で確かめ直す。
- 試験（app `an_outside_change_while_applying_stays_on_the_restored_table`）：検査の段の手順を当て始め、原本に行を足して `check_outside` → `refresh_procedure`。当てるのが止まり、表の版は当てる前のまま、`outside()` が残る。直しを外すと落ちることを確かめた。
- 検査：lint・lint-windows・conformance、Linux の app 365 件。`tools/windows-tests.sh procedure outside` で Windows の app 21 件。
- 読んでいないもの（レビュー）：照合の段の途中の Esc で裏の仕事が本当にやめるか、保存中に開いたパレットからの `:check-split`、Windows の実機。

## 536. #1503 作り直した 1.7.0 の候補を main `7e200d9` で作り直した（第 532 節の続き）

- 第 532 節の候補（main `a22c959`）の後に、1.7.0 の範囲の直し #1499・#1501 と、キーの変更 #1497 が入った。施主はまだ使っていないので、同じフォルダ（`Downloads\NeNeLedger-1.7.0-candidate-2\`）に上書きした。
- `make msix`・`make dist`。包みと ZIP の exe の SHA-256 は同じ（`1abd1696…fb`）。包み `49fbb9e0…fc67`、ZIP `62aa6ec2…bd61`。`SHA256SUMS.txt` も替えた。
- その exe を Windows で 2 行の CSV を指定して起こし、窓の題が出ること、閉じた後も CSV のバイト列が元のままであることを確かめた。止めたのは自分の起こした PID だけ。
- 確かめていないこと：WACK、包みのインストール、Store 版からの更新、施主の実機での操作。

## 537. #1506 1.7.0 の WACK と Store への提出（ADR 0035）

- 対象：第 536 節の包み（`49fbb9e0…fc67`）。WACK の前と提出の前にハッシュを測り、一致した。
- WACK（10.0.26100.7705・管理者）：2026-12-20 21:10 JST、24 件、総合 WARNING。1.6.0 の報告の XML と並べて読み、落ちた検査は同じ 2 項目だった。
- 提出：21:17:22 JST、Submission 7。施主が Partner Center にサインインし、施主の「申請代行お願い」の下で開発の席が Chromium を CDP で動かした。開き直した後の表示は「Update in certification」。
- 照合：保存後に書き出し直した掲載 CSV と取り込んだ CSV の差が 0 件、画像 24 枚の SHA-256 が原本と一致、公開の方法は「Publish now を選ぶまで公開しない」。
- 確かめていないこと：認定の結果、公開、包みのインストール、Store 版からの更新、作り直した候補の施主の実機での操作。

## 538. #1511 1.7.0 の Microsoft Store での公開の確認（ADR 0035）

- 対象：第 537 節で提出した Submission 7（`NeNeLedger_1.7.99.0_x64.msix`）。公開は施主が手で行い、施主の報告で知った。
- 測り方：2026-12-23 23:38 JST、`https://displaycatalog.mp.microsoft.com/v7.0/products/9NWL80964HVB?market=<地域>&languages=<言語>` を JP/ja-JP・US/en-US・CN/zh-CN・TW/zh-TW・KR/ko-KR・ES/es-ES の 6 組で読んだ。
- 結果：6 組とも `PackageFullName` は `HideyukiMori.NeNeLedger_1.7.99.0_x64__3sft4ch5kzywy` の 1 つだけ。返った言語は要求と同じ、Screenshot の画像は各 4 枚、`LastModifiedDate` は `2026-12-23T14:28:14Z`。
- 確かめていないこと：掲載文と画像のバイト列が原稿と同じか、Store からのインストール、Store 版 1.6.0 からの更新、個々の端末への更新時期。

## 539. #1513 GitHub Releases 1.7.0 の公開 ZIP の確認（ADR 0032）

- 対象：タグ `v1.7.0`（main `55f85c0`）。`git diff --stat 7e200d9 55f85c0 -- crates Cargo.toml Cargo.lock tools assets` は空で、Store の包みの元からの差は文書だけ。
- 公開：Release ワークフローの run 51360990979 が成功し、2026-12-23 23:53 JST（14:53 UTC）に Latest として公開された。資産は `nene-ledger-1.7.0-windows-x86_64.zip`（3,425,201 バイト）と `.sha256`。
- 測り方：`gh release download v1.7.0` で取得し、`sha256sum -c`、`unzip -tq`、展開して手元の候補（第 536 節）と `diff -rq`、`file nene-ledger.exe`。
- 結果：SHA-256 は `09c7001a517a15ac512eeee1c5ff76eb2acbddb25bcd87bcc6daa266ce0144e1` で一致、ZIP に誤りなし、11 ファイル。候補との違いは `nene-ledger.exe` だけ（公開版 `5149c1d0…d0ba`、候補 `1abd1696…f7fb`）。公開版は PE32+ x86-64 の GUI。
- 確かめていないこと：公開 ZIP の実行ファイルの起動と操作、SmartScreen の表示。
