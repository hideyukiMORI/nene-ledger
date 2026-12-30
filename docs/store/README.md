# Microsoft Store への提出（ADR 0035・GitHub Issue #342）

> **[Microsoft Store で 1.7.0 を公開中](https://apps.microsoft.com/detail/9NWL80964HVB)**（2026-12-23、Store ID `9NWL80964HVB`）。掲載は6言語。[GitHub Releases](https://github.com/hideyukiMORI/nene-ledger/releases/latest) の最新 ZIP は [1.7.0](https://github.com/hideyukiMORI/nene-ledger/releases/tag/v1.7.0)（2026-12-23）。
>
> 1.0.0 の公開は 2026-12-09、1.1.0 と 1.2.0 は 2026-12-13、1.3.0 と 1.4.0 は 2026-12-15、1.6.0 は 2026-12-16（1.5.0 は公開していない）、1.7.0 は 2026-12-23。以下の準備・検査記録は各作業時点の状態を示す。

Win32 の exe を MSIX に包み、Microsoft Store に出すための手順と、済んだこと・施主にしてもらうことの一覧。決めごとの理由は [ADR 0035](../adr/0035-microsoft-store-msix.md)。

## 1. 置き場

| もの | 場所 |
| --- | --- |
| MSIX の宣言の型（`@…@` を埋める） | `packaging/msix/AppxManifest.xml.in` |
| Identity（Partner Center の値） | `packaging/msix/identity.env`（2026-12-08 に Partner Center の値を写した） |
| アイコンの元とロゴ | `packaging/msix/icon.svg`・`packaging/msix/Assets/*.png`（`tools/icons.sh` で作る・比べた画像は `icon/`） |
| 包みを作る | `make msix`（`tools/msix.sh`）→ `out/msix/NeNeLedger_<版>_x64.msix` |
| 版の写し方の確かめ | `make msix-check`（`make check` からも呼ぶ） |
| 認定の検査（WACK） | `tools/wack.ps1`（管理者の PowerShell） |
| 掲載の文 | `listing-<言語>.md`（[日本語](listing-ja.md)・[英語](listing-en.md)・[簡体字](listing-zh-hans.md)・[繁体字](listing-zh-hant.md)・[韓国語](listing-ko.md)・[スペイン語](listing-es.md)） |
| 個人情報の方針 | [privacy-policy.md](privacy-policy.md) |
| スクリーンショット（Windows で撮った） | 今の版は `screenshots/1.7.0/<言語>/`（1560×940・4 枚ずつ）。1 枚目に足した画像は `screenshots/lead/<言語>/`（Submission 8 で提出・#1551）。最初の版は `screenshots/01.png`〜`04.png`（1366×768） |

## 2. 済んだこと（2026-11-09・実行した結果）

- `make msix` で `NeNeLedger_0.1.2.0_x64.msix`（`0.1.0-preview.1` → `0.1.1.0`）ができた。`makeappx pack` が宣言をスキーマで検査して通った。中身は exe・LICENSE・THIRD-PARTY-NOTICES.txt・ロゴ 10 枚・`resources.pri`
- 施主の機械（開発者モードが有効）で包みの中身を `Add-AppxPackage -Register` で登録し、`Invoke-CommandInDesktopPackage` で `mixed.csv` を渡して包みの中で起動した。窓が正しく描かれ（暗い配色・`PrintWindow` で撮った）、6 秒以上生きていた。確かめた後に `Remove-AppxPackage` で外した
- スクリーンショット 4 枚を、施主の機械の Windows で 1366×768 に広げた窓から撮った（設定は一時のフォルダに替えて、施主の設定を変えずに）。積んだ PR #341 の時点の exe（検索と置換の見直しが入った版）
- 通信しないことは CNF-016（外へ送る API を書けない）が守っている（個人情報の方針の裏づけ）
- exe の依存は Windows の DLL だけ（`objdump -p`）。インストール先（読み取り専用）には書かない（設定は `%APPDATA%`・保存はファイルの隣の一時ファイルから置き換え）

## 3. 施主にしてもらうこと（順に）

1. **Partner Center に開発者として登録する**（個人なら無料）：<https://partner.microsoft.com/dashboard/registration>
2. **アプリの名前を予約する**：「アプリとゲーム → 新しい製品 → MSIX または PWA アプリ」で `NeNe Ledger`
3. **Identity の 3 つの値を `packaging/msix/identity.env` に写す**：製品の「製品 ID」の `Package/Identity/Name`・`Package/Identity/Publisher`・`Package/Properties/PublisherDisplayName`。写したら `make msix` で作り直す（2026-12-08 に済み・下の「2026-12-08」の節）
4. **WACK を走らせる**：管理者の PowerShell で
   ```powershell
   cd <リポジトリのフォルダ>   # WSL のリポジトリなら \\wsl.localhost\<distro>\…
   powershell -ExecutionPolicy Bypass -File tools\wack.ps1 -Package out\msix\NeNeLedger_1.0.99.0_x64.msix
   ```
   10〜20 分。結果（総合と落ちた検査）をリナに渡せば gate-proofs に記録する
5. **提出の項目を埋める**（ADR 0035 の「施主に決めてもらうこと」の推しのとおりなら）：
   - 値段：無料・市場：すべて
   - 区分：仕事効率化（Productivity）
   - 年齢区分：IARC の質問票（暴力・課金・利用者どうしのやりとり 無し・ネットワーク 使わない）
   - 個人情報の方針の URL：[privacy-policy.md](privacy-policy.md) を GitHub で開いた URL（`https://github.com/hideyukiMORI/nene-ledger/blob/main/docs/store/privacy-policy.md`）
   - 追加のライセンス条項：`LICENSE`（ADR 0009）の本文
   - 掲載の文：[listing-ja.md](listing-ja.md)（日本語）・[listing-en.md](listing-en.md)（英語）
   - スクリーンショット：`screenshots/01.png`〜`04.png`
   - 包み：`out/msix/NeNeLedger_<版>_x64.msix`（Identity を替えて作り直したもの）
6. 提出して審査を待つ（数日）

## 4. main に入ったもの（2026-11-09）

- 検索・置換・パレット・表の画面の見直し（#346〜#372）・この包み（#373）・引数なしの起動と Ctrl+O（#374）・窓のアイコン（#375）・F8 で壊れた行へ（#377）。main で `make msix` を作り直した
- 次のプレビュー版 `0.1.0-preview.2` の準備（版と `docs/release/0.1.0-preview.2.md`）。MSIX の版は `0.1.2.0`
- スクリーンショットは #374・#375・#377 の前の版で撮った（画面の見た目は同じ）

## 4b. main に入ったもの（2026-11-15）

- 詳細ペインで直す（#452〜#478）・パレットの目録と「≡ 操作」（#420〜#448）・「セルが無い」所の市松（#436〜#444）・アイコンの作り直し（#450）
- 次のプレビュー版 `0.1.0-preview.3` の準備（版と `docs/release/0.1.0-preview.3.md`）。MSIX の版は `0.1.3.0`
- 当時のスクリーンショットは2026-11-09の版だった。2026-12-03に現行の詳細編集/検索/操作一覧の4枚へ更新した（下記・#739）

## 5. 残っていること（正直に）

- **WACK はまだ走らせていない**（`appcert.exe` は昇格が要り、WSL から起動できない。UAC の確認を施主の画面に勝手に出さなかった）
- Identity は 2026-12-08 に Partner Center の値へ替えた（下の「2026-12-08」の節）
- アイコンは 2026-11-09 に NeNe の兄弟と同じ作法で作り直した（ADR 0035 の決定 7）。替えるなら `icon.svg` を差し替えて `tools/icons.sh`。ストアのスクリーンショット（`screenshots/`）は2026-12-03に更新済み。自前のタイトルバーにはアイコンを表示しないため、これらはシェルのアイコン表示の証拠ではない
- タグから CI で MSIX を作る手順はまだ（ADR 0035 の planned）
- ストアの「仕事効率化」の区分・年齢区分・審査の可否は、出してみるまで分からない

## 2026-12-03 の構築確認（GitHub Issue #729）

最新の保存取消修正#727を含むコードから、ローカル試験用Identityの0.1.3.0 x64 MSIXを2回構築した。makepri/makeappx成功、同梱exe・LICENSE・著作権表示・各PNGの一致、manifestとZIPの検査はgate-proofs第179節。以前の固定作業領域は削除せず、実行ごとの専用領域を使う。`CARGO_TARGET_DIR`を指定した場合もCargoに出力先を問い合わせる。

これは包みの構築確認であり、最新候補のインストール・WACK・Store認定を済ませた記録ではない。正式な製品IDは引き続き未設定。作業領域は検証用に残して場所を出力するため、内容を保存してから不要な領域を片付ける。

## 2026-12-03 のパッケージ内起動確認（GitHub Issue #731）

上の2回目のlayoutを、開発者モードで`Add-AppxPackage -Register <layout>\AppxManifest.xml`により登録し、`Invoke-CommandInDesktopPackage`で専用CSVを開いた。日本語・引用されたカンマ・先頭ゼロを含む表示、通常終了、登録解除、CSV原本不変を確認（gate-proofs第180節）。開発用のlayout登録では`-DisableDevelopmentMode`を付けない。

これは署名済みパッケージの通常インストール/更新試験とは別。WACKは未実行、正式Identityも未設定であり、Store提出の準備完了とはしていない。

## 掲載下書きの保証範囲（2026-12-03・GitHub Issue #733）

日英の掲載下書きを現行機能へ照合した。「瞬時」の無条件な速度保証を外し、型の自動変換をしないことと文字コードの往復変化を区別する。通常保存のバイト保持は編集や行・列構造変更の影響がない原本行について説明し、保存後Undoは通常セル編集と構造変更で異なることを明記した。全部置換の件数/条件の確認を、未実装の行ごとのプレビュー表と混同しない。

根拠は[機能一覧](../FEATURES.md)のSAVE-04/UNDO-01/FIND-02/SORT-01、[保存の規則](../adr/0025-save-by-replacement-and-windows-locks.md)、[行列操作と保存後の履歴](../adr/0027-row-and-column-insert-delete.md)、検証記録の第140〜180節。掲載文の「次の提出候補」は版番号や公開の決定ではない。Partner Centerへ転記する前に、実際に提出する候補と照合する。

## WACK補助の結果ファイル（GitHub Issue #735）

`tools/wack.ps1`はreset/testの終了コードが非0なら停止する。報告はMSIXと同じフォルダの`<パッケージ名>.<実行ごとのGUID>.wack.xml`へ残し、最後に場所を表示する。過去のXMLを今回の合格根拠として読まず、以前の報告も削除しない。Windows PowerShellで直接実行できるようBOM付きUTF-8を維持する。

`powershell -NoProfile -ExecutionPolicy Bypass -File tools\wack-test.ps1`は実WACKを起動しない補助スクリプトの試験。これが成功しても、MSIXのWACK検査やStore認定が済んだことにはならない（gate-proofs第181節）。

## 提出版の番号とローカル試験版（GitHub Issue #737）

**現在の`0.1.3.0`はローカル試験用であり、そのままStore提出に使えることを確認した版ではない。** [MicrosoftのStore向け版番号要件](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/package-version-numbering?pivots=store-installer-msix)は、先頭の成分を非0、最後を0、各成分を65535以下としている。正式Identityへの変更に加え、提出前にCargo.tomlの版と既存写像（ADR0035決定3）から得られる提出版を決める必要がある。ここでは版を上げたり写像へオフセットを加えたりしていない。

`make msix-check`は変換規則と成分上限の試験。巨大数の桁あふれ・先頭ゼロ・不正な末尾・範囲外は、構築前に拒否する（gate-proofs第182節）。ローカル用0.xの変換成功やmakeappxの成功は、Storeの提出条件をすべて満たした証拠ではない。


## 2026-12-03 の掲載画像（GitHub Issue #739）

現行Windows版の実窓を1366×768で撮り直した。画像は加工していない。配色は`neutral-light`、拡大100%、専用設定の詳細ペインを開いた。撮影用の[架空の商品CSV](screenshots/products.csv)はデータ12行と見出し1行で、実在の顧客や連絡先を含まない。

| ファイル | 内容 |
| --- | --- |
| [01.png](screenshots/01.png) | 表と詳細ペイン。品番`000001`など先頭ゼロを表示 |
| [02.png](screenshots/02.png) | 改行を含む備考を詳細ペインで編集している状態。Enter確定/Alt+Enter改行/Esc取消の案内 |
| [03.png](screenshots/03.png) | 「ノート」の検索と一致箇所、検索条件 |
| [04.png](screenshots/04.png) | 「≡ 操作」から開く操作目録。検索入力とショートカット |

再現は専用設定でCSVを開き、窓を1366×768へ変更し、品番の列幅を広げ、詳細ペインの境界を下げる。01を撮った後、最初の備考を選び詳細本文をダブルクリックして02、Escで取消してCtrl+Fから「ノート」を検索し03、Escで閉じ「≡ 操作」で04を撮る。ファイルは保存せず閉じた。

実行ファイルはgate-proofs第179・180節で使ったものと同じSHA-256 `737fa67cbc97cb5a638062098847c3e2447c250f101cd7bd8b4b17a69f1aa5f1`。現行main `e274931`までの間にRust/Cargoの変更がないことを確認して再利用した。4枚を目視し、寸法を検査。CSVのSHA-256 `3b601661b6ee49626031c37215fc841ec6a488dce21f5072929028b0b7ec517d`は前後不変、専用設定へ隔離し、撮影用プロセスの終了を確認した（QLT-013）。

これは掲載用の画面確認であり、手動IME/全倍率/Store認定の検証ではない。提出版が変わった場合は画面との整合を再確認する。正式Identityと提出版は未確定で、Storeへはまだ送っていない。

## 2026-12-07 の施主の決定と、1.0.0 の準備（GitHub Issue #801）

施主が申請を進めると決めた。Partner Center でアプリの名前は予約済み。

- **製品の版を 1.0.0 にする**（上の「提出版の番号」の問いへの答え）。MSIX の版は既存の写像（ADR 0035 の決定 3）で `1.0.99.0` になる。先頭が非 0・最後が 0・各成分が 65535 以下、を満たす（`make msix-check` に例を足した）
- **6 言語とも出す**。宣言の `Resources` に `zh-CN`・`zh-TW`・`ko-KR`・`es-ES` を足した。掲載の文は日本語と英語のまま（ほかの言語の掲載は足していない）
- 掲載の文から「プレビュー版」の断りを外し、画面の言語と新機能を今の main に合わせた。**日本語以外の文言は母語の人による確認がまだ**であることを、現在の制限に書いた
- リリースノートは [docs/release/1.0.0.md](../release/1.0.0.md)
- **まだのこと**: Identity は仮の値のまま（施主から 3 つの値を受け取って写す）。1.0.0 の包みの構築・包みの中での起動・WACK は、Identity を写してから行う。GitHub の Release（v1.0.0）は出していない（`release.yml` は「プレリリース」の印で出す作りのままなので、出すなら直す）。掲載のスクリーンショット 4 枚は日本語の画面で、2026-12-03 の版のもの
- M2 の実機確認が残ったまま 1.0.0 を名乗る。機能の状態（FEATURES）は変えていない

## 2026-12-08 の正式の Identity と 1.0.0 の包み（GitHub Issue #801）

施主から Partner Center の「製品 ID」の 3 つの値を受け取り、`packaging/msix/identity.env` に写した（`Package/Identity/Name`・`Package/Identity/Publisher`・`Package/Properties/PublisherDisplayName`）。上の 12-07 の節の「まだのこと」のうち、Identity・1.0.0 の包みの構築・包みの中での起動はここで済んだ。

- `make msix` で `out/msix/NeNeLedger_1.0.99.0_x64.msix` を作った（17 個・exe は main `e3dd4f7` の 1.0.0）。宣言の `Identity` と `PublisherDisplayName` が写した値になっていることを、包みから取り出して見た
- 包みの中身を開発用に登録すると、Windows が導いた Package Family Name が **Partner Center の表示と一致**した（発行者の値を写し間違えると、ここが食い違う）。包みの中で専用の CSV を開き、窓を撮り、通常の終了・登録の解除・CSV の不変を確かめた（gate-proofs 第 208 節）
- **まだのこと**: WACK（施主が管理者の PowerShell で走らせる・上の 3 の 4）、Partner Center での提出、署名された包みの通常のインストールと更新。`out/` は git に入れないので、提出に使う包みは提出の直前に `make msix` で作り、SHA-256 を記録する

## 2026-12-08 の掲載画像の照合（GitHub Issue #801）

掲載の 4 枚（2026-12-03 に撮ったもの）を、提出する 1.0.0 の exe（main `e3dd4f7` の構築・SHA-256 `c9df92a652196c9c4a5ff5e9b7e8770cfc47654e0aa30fa275883b4bf9c7bf7f`）の画面と照らした。上の「2026-12-03 の掲載画像」と同じ見本・同じ専用の設定（`neutral-light`・100%・詳細ペインを開く）・同じ操作で 4 枚を撮り直し、画素で比べた。

- `01.png`・`02.png`・`03.png` は **全画素が同じ**だった。差し替えていない
- `04.png` は、操作の数が `59 / 59` から `60 / 60` になった所（「表示言語を選ぶ」が増えた）と、それに伴う右の帯の長さだけが違った。**04 だけを差し替えた**
- 03 を同じ画にするには、探す欄に「ノート」と打った後に Alt+K（ひら/カタを区別）と Enter（次の一致へ）が要る。上の手順に書かれていなかったので、ここに書く
- 見本の CSV の SHA-256 は前後で同じ。撮影用のプロセスは通常の終了で閉じた。記録は gate-proofs 第 209 節

4 枚とも日本語の画面のままである（ほかの言語の画面は掲載に足していない）。

## 2026-12-08 の文言の直しの後の包みと掲載画像（GitHub Issue #814）

同じ日に、残っていた日本語の文を文言の表へ移し（GitHub Issue #810）、日本語の文言を直した（GitHub Issue #812）。exe が変わったので、包みを作り直して確かめ直した。**上の節の包み（SHA-256 `1d6fad1d…`）は提出しない。**

- 包み：main `1466937` から `make msix`。`NeNeLedger_1.0.99.0_x64.msix` の SHA-256 は `2c673b14f9d640b139e5b87c464d5b05d54f84fca035ae54bd00252ec02cc8be`、中の exe は `c88a8ce8784917a66f42580bc413b73f2a94d4a2080d9d03aaf4b8324e041f89`
- 包みの中での起動：配置を登録して起動し、窓の題（`sample.csv — NeNe Ledger`）・6 秒後の生存・通常の終了・登録の解除・見本の CSV の SHA-256 が前後で同じことを確かめた。Windows が導いた名前は `HideyukiMori.NeNeLedger_3sft4ch5kzywy`
- 掲載の画像：上の「2026-12-08 の掲載画像の照合」と同じ見本・設定・操作で 4 枚を撮り直し、画素で比べた。`01.png`・`04.png` は全画素が同じ。`02.png` は、詳細ペインの案内が「直している · …」から「編集中 · …」に変わった所だけが違ったので、**02 だけを差し替えた**（新しい SHA-256 `d6927c512d0fc105bcfa67f949eeadf36bd2dee4cd0546e9d59e720d351cd94a`）。`03.png` は、条件の札のチェックの印の縁の 7 画素が、濃さで最大 16/255 だけ違った（文や配置の違いは無い。字の描画のゆらぎと見て差し替えていない）
- **WACK はまだ**（管理者の PowerShell が要る。施主の手番）。記録は gate-proofs 第 212 節

## 2026-12-08 の WACK の結果（GitHub Issue #816）

施主が管理者の PowerShell で、上の節の包み（SHA-256 `2c673b14f9d640b139e5b87c464d5b05d54f84fca035ae54bd00252ec02cc8be`）に `wack.ps1` を走らせた（22:05・App Certification Kit 10.0.26100.7705・Windows 11 Pro）。

**総合は `WARNING`（`PASS` ではない）。** 24 の検査のうち 22 が合格、合格でないのは次の 2 つ。

| 検査 | 結果 | 報告の文 | 中身 |
| --- | --- | --- | --- |
| ブロック済みの実行可能ファイル（任意の検査） | FAIL | `CreateProcessW` への参照がある／`cmd.exe` への参照がある | `CreateProcessW` は、新しい表やファイルを別の窓で開くときに自分の exe を起動するのに使う（`adapters-windows` の `new_window.rs`）。`cmd.exe` の文字列は、このリポジトリのコードには無く、Rust の標準ライブラリ（バッチファイルを起動する経路）が exe に持ち込む。製品は `cmd.exe` を起動しない |
| DPIAwarenessValidation（必須の検査） | WARNING | バイナリを処理できませんでした／DPI 対応ではありません | 製品は起動時に `SetProcessDpiAwarenessContext`（Per-Monitor V2）を呼んでいる（ADR 0002 の 4）が、exe に埋め込みのマニフェストが無いので、検査は宣言を見つけられない |

- 任意の検査の FAIL は総合を落としていない（総合は WARNING）。**ストアの認定がこの 2 つをどう扱うかは、提出してみるまで分からない**
- DPI の警告を消すには、exe にマニフェスト（`dpiAwareness` = `PerMonitorV2`）を埋め込む。構築の経路（リソースの埋め込み）を足す変更で、exe が変わるので包みの作り直しと WACK のやり直しが要る。**入れるかは施主の判断**
- `wack.ps1` は、合格でない検査だけを挙げるはずの所で、全部の検査を `System.Xml.XmlElement: <名前>` と出していた（`RESULT` が CDATA の要素で、文字列との比較が効いていなかった）。合格でない検査だけを、結果の語・必須か任意か・報告の文と一緒に出すように直した。今回の報告に当てて、上の 2 つだけが出ることを確かめた
- ADR 0035 の「WACK の合格を記録してから active」は、**合格ではないので満たしていない**。状態は変えていない。記録は gate-proofs 第 213 節

## 2026-12-08 の英語の掲載画像（GitHub Issue #818）

英語の掲載に使う 4 枚を [screenshots/en/](screenshots/en/) に足した（施主の指示）。日本語の 4 枚と同じ exe（SHA-256 `c88a8ce8784917a66f42580bc413b73f2a94d4a2080d9d03aaf4b8324e041f89`・提出する包みの中のもの）・同じ窓の大きさ（1366×768）・同じ配色と倍率で、設定の `language = en` と、英語の[架空の商品 CSV](screenshots/en/products.csv)（データ 12 行と見出し 1 行。実在の顧客や連絡先を含まない）で撮った。画像は加工していない。

| ファイル | 内容 |
| --- | --- |
| [en/01.png](screenshots/en/01.png) | 表と詳細ペイン。`000001` など先頭ゼロを表示 |
| [en/02.png](screenshots/en/02.png) | 改行を含む Notes を詳細ペインで編集している状態 |
| [en/03.png](screenshots/en/03.png) | `Notebook` の検索と一致箇所、検索条件 |
| [en/04.png](screenshots/en/04.png) | 「≡ Menu」から開く操作目録 |

- 操作は日本語の 4 枚と同じ流れ。違う所：Code の列と Qty の列の幅を広げた（英語の見出しでは Qty が「…」になるため）。03 は `Notebook` と打って Enter。かなの区別（Alt+K）は入れていない
- 4 枚を目で見た。見本の CSV は前後で同じ。撮影用のプロセスは通常の終了で閉じた
- **写っている不具合**：03 の検索の欄で、カーソルが最後の字 `k` に重なっている（GitHub Issue #819）。直すと exe が変わるので、この提出には入れていない
- 記録は gate-proofs 第 214 節

## 2026-12-09 の公開（GitHub Issue #801）

施主から「申請が通った」と報告を受けた。掲載の URL は <https://apps.microsoft.com/detail/9NWL80964HVB>（Store ID `9NWL80964HVB`）。

- 確かめたこと：この URL を日本（`hl=ja-jp&gl=JP`）と米国（`hl=en-us&gl=US`）の指定で取り、どちらも HTTP 200 で、題が「NeNe Ledger - Windows に無料でダウンロードしてインストールする | Microsoft Store」／「NeNe Ledger - Free download and install on Windows | Microsoft Store」だった（2026-12-09）
- **確かめていないこと**：掲載のページの本文（版・区分・年齢区分・対応言語・説明の文。スクリプトで描かれるので取れなかった）、ストアからのインストールと起動、ストアが署名した包みの中身が提出した包み（SHA-256 `2c673b14…c8be`）と同じ exe であること、更新の経路
- 上の「2026-12-08 の WACK の結果」の 2 つ（`CreateProcessW`／`cmd.exe` の参照・DPI の宣言が exe のマニフェストに無い）は直さずに出して、認定を通った。次の版で直すかは別に決める
- ADR 0035 の planned（WACK の合格・タグから CI で MSIX を作る）は変えていない。GitHub の Release（v1.0.0）は出していない
- README・ROADMAP・DEVELOPMENT_WORKFLOW・掲載の文の見出し・リリースノートを公開後の状態に合わせた。記録は gate-proofs 第 215 節

### 次の版を出すとき

1. `Cargo.toml` の版を上げ、`docs/release/<版>.md` と掲載の文の「新機能」を書く（MSIX の版は前より大きくなければ受け取られない・ADR 0035 の決定 3）
2. `make msix` → 包みの中での起動 → `tools/wack.ps1`（管理者の PowerShell）→ SHA-256 を記録
3. Partner Center で同じ製品に新しい提出を作り、包みを差し替えて出す（施主の手番）

## 2026-12-12 の 1.1.0 更新候補（GitHub Issue #847）

[変更点](../release/1.1.0.md)・[日本語原稿](listing-ja.md)・[英語原稿](listing-en.md)を用意した。Store への提出・公開はまだ。1.0.0 と同じ製品を更新する。

- 提出候補は `NeNeLedger_1.1.99.0_x64.msix`。SHA-256 は `04796b579e59a8d4b2a6f7d9b0a700f81d457a4c6fcba81ce483b4ad7f3bb369`。作り直した場合はハッシュを再確認する。
- 日本語の[掲載画像](screenshots/1.1.0/ja/)と英語の[掲載画像](screenshots/1.1.0/en/)をそれぞれ同じ言語の架空の商品 CSV で撮影。01 は元の表、02 は数量の降順、03 は数量 18 以上の 7 行、04 は F1 の Vim 練習で j を押した直後。1366 × 768、neutral-light、100% の実画面で加工なし。
- パッケージ展開後の exe の起動は確認済み。この時点で未確認だった登録下の起動と WACK は次節に記録した。署名された更新は未確認。既存のストア版を使用中の環境では開発用の同一 Identity の登録を避け、検証環境を分ける。前回の WACK の判定は今回の判定に流用しない。検証記録は gate-proofs 第 228 節。

## 2026-12-12 の 1.1.0 開発登録と WACK（GitHub Issue #850）

第 228 節と同じ MSIX（SHA-256 `04796b579e59a8d4b2a6f7d9b0a700f81d457a4c6fcba81ce483b4ad7f3bb369`）を使用。既存の Store 版と開発登録は同居できなかったため、既存版を外して開発用に登録した。パッケージ ID を持つプロセスで見本を開き、数量の降順、数量 18 以上の 7 行への絞り込み、Vim 練習を確認した。検証後、開発登録を解除した。

管理者の PowerShell で `tools/wack.ps1` を実行した。WACK の総合判定は **WARNING**。24 項目中 22 項目が PASS。残る 2 項目は前版と同じだった。

| 項目 | 必須区分 | 結果 | 検出内容 |
| --- | --- | --- | --- |
| ブロック済みの実行可能ファイル | 任意 | FAIL | CreateProcessW と cmd.exe への参照 |
| DPIAwarenessValidation | 必須 | WARNING | バイナリを処理できず DPI 対応を確認できなかった |

判定は WACK の XML から確認した。前版の認定結果は今回の認定を保証しない。Store への提出、認定、署名済みの更新は未実施。詳細は gate-proofs 第 229 節。

## 2026-12-13 の 1.1.0 の GitHub Release と Store への提出（GitHub Issue #854）

施主の決定（「リリースしよう」「うん、出す」「押して」）で、WACK の WARNING を残したまま 1.1.0 を出した。

### GitHub Release

- `release.yml` を、先行版でないタグは通常のリリースとして置くように直した（GitHub Issue #852・ADR 0032 の補足）。その統合（main `356cda9`）にタグ `v1.1.0` を打ち、<https://github.com/hideyukiMORI/nene-ledger/releases/tag/v1.1.0> に「Latest」として出た
- 公開された zip を落とし直し、添えられた SHA-256 と一致すること、中の exe が Windows で `NeNe Ledger 1.1.0` と返すことを確かめた。zip の exe は CI の構築で、Store の MSIX の中の exe とは別の構築。画面の操作は確かめていない
- 1.0.0 の GitHub Release は無いまま

### Store への提出（Submission 2）

- 15:28:13（JST）に「Submit for certification」を押した。直後の表示は「Update in certification」。Submission 1（1.0.0）は公開されたまま
- 包みは第 228・229 節と同じ `NeNeLedger_1.1.99.0_x64.msix`（SHA-256 `04796b579e59a8d4b2a6f7d9b0a700f81d457a4c6fcba81ce483b4ad7f3bb369`。アップロードの直前に測り直した）。Partner Center で Validated。`1.0.99.0` の包みは、版の大きい包みが同じ利用者を覆うので Partner Center の既定で外れた
- 掲載は日本語と英語。説明・新機能・短い説明・製品の機能 18 項目・画像 4 枚を 1.1.0 の原稿と画像に差し替えた。保存の後に画面を開き直して読み戻し、文は原稿と一致、画像 8 枚はバイト列が一致した
- **英語のキーワードは 1.0.0 の掲載では空だった。** 原稿の 7 語（`CSV, TSV, table, editor, Shift_JIS, encoding, large files`）を入れた
- Pricing and availability・Properties・Age ratings・Submission options・認定の担当への注記は Submission 1 から変えていない。**公開の止め方は「認定を通ったらすぐ公開」**（1.0.0 の提出で聞けていなかった選択は、これだった）。注記には WACK の 2 つの指摘の説明が残っている
- Partner Center の操作は、施主がサインインした Chromium を開発の席が CDP で動かして行った。サインインは施主の手で、最後のボタンは施主の「押して」の後に押した
- **確かめていないこと**: 認定の結果。ストアが署名した包みでの更新（1.0.0 → 1.1.0）。ストアからのインストールと起動。記録は gate-proofs 第 230 節

### 公開（同日・GitHub Issue #857）

- 15:57（JST）に Partner Center の製品の概要が「Congrats! Your product is now updated.」「Your latest product is now available on Microsoft Store.」になり、Store presence が Submission 2 を指していた。提出から 30 分以内に認定と公開が済んだ
- ストアの公開カタログ（`storeedgefd.dsx.mp.microsoft.com` の製品の情報・日本）の `LastUpdateDateUtc` は `2026-12-13T06:45:35Z`（15:45:35 JST）で、掲載の文に 1.1.0 で足した語（Vim・見本の表）が入っていた
- WACK の 2 つの指摘（第 229 節）は今回も認定を止めなかった。ADR 0035 の planned（WACK の合格）は変えていない
- **確かめていないこと**: 配られている包みの版を自分の目では見ていない（カタログの応答に版の欄が無かった）。ストアが署名した包みでの更新（1.0.0 → 1.1.0）とインストール・起動。記録は gate-proofs 第 231 節

## 2026-12-13 の 1.2.0 更新候補（GitHub Issue #869）

施主の決定（「出す」「スクリーンショットをダークモード系のテーマのものも混ぜたい」「ダーク系は完全にバックが黒に近いものも入れて」「全部任せる」）で用意した。[変更点](../release/1.2.0.md)・[日本語原稿](listing-ja.md)・[英語原稿](listing-en.md)。中身は、行番号と列見出しの印で飛ぶ（ADR 0044）と、カーソルの枠の動き（既定オフ・ADR 0045）。

- 提出候補は `NeNeLedger_1.2.99.0_x64.msix`。SHA-256 は `7662659eaf9922b1243106fccfc4dc51c0ad7f4be60f96c5b466cc67db8f20bb`。作り直した場合はハッシュを再確認する。
- 掲載画像は日本語（[ja](screenshots/1.2.0/ja/)）と英語（[en](screenshots/1.2.0/en/)）で各 5 枚。同じ言語の架空の商品 CSV を、1366 × 768・100% の Windows の実画面で撮り、加工していない。

| 画像 | 配色（`--theme`） | 画面 |
| --- | --- | --- |
| 01 | `neutral-light` | 開いた直後の表 |
| 02 | `tokyo-night`（ダーク） | パレットの「印を出して飛ぶ」で行番号と列見出しに印が出た所 |
| 03 | `neutral-light` | 「数量」の列見出しのメニュー |
| 04 | `lunaperche`（背景が黒 `#000000`） | 数量 18 以上の 7 行に絞り込んだ所 |
| 05 | `github-dark`（背景 `#0d1117`） | F1 の Vim 練習で j を押した直後 |

- 撮影は設定を一時のフォルダに替えて行い（施主の設定は変えていない）、見本の CSV は撮影の前後で同じ SHA-256 だった。
- **確かめていないこと**: WACK（管理者の昇格が要り、開発の席からは走らせられない。パッケージの登録は施主の機械の Store 版と同居できない）。パッケージ登録下の起動。ストアが署名した包みでの更新。前の版の WACK の判定はこの版に流用しない。検証記録は gate-proofs 第 236 節。

## 2026-12-13 の 1.2.0 の GitHub Release と Store への提出

施主の決定（「出す」「全部任せる」）で、WACK を走らせずに 1.2.0 を出した。

### GitHub Release

- main `a7834cd` にタグ `v1.2.0` を打ち、<https://github.com/hideyukiMORI/nene-ledger/releases/tag/v1.2.0> に zip と SHA-256 が置かれた（Latest）。
- 公開された zip を落とし直し、添えられた SHA-256 と一致すること、中の exe が Windows で `NeNe Ledger 1.2.0` と返すことを確かめた。zip の exe は CI の構築で、Store の MSIX の中の exe とは別の構築。画面の操作は MSIX の側の exe で見た（前節）。

### Store への提出（Submission 3）

- 19:34:41（JST）に「Submit for certification」を押した。直後の表示は「Update in certification」。Submission 2（1.1.0）は公開されたまま。
- 包みは前節と同じ `NeNeLedger_1.2.99.0_x64.msix`（SHA-256 `7662659eaf9922b1243106fccfc4dc51c0ad7f4be60f96c5b466cc67db8f20bb`。アップロードの直前に測り直した）。Partner Center で Validated。`1.1.99.0` の包みは、版が上の包みがあるので保存のときに外れた。
- 掲載は日本語と英語。説明・新機能・短い説明・製品の機能 20 項目・画像 5 枚を 1.2.0 の原稿と画像に差し替えた。保存の後に画面を開き直して読み戻し、文は原稿と一致、画像 10 枚はバイト単位で一致した。キーワードは 1.1.0 のまま（日英 7 語ずつ）。
- Pricing and availability・Properties・Age ratings・Submission options（認定を通ったらすぐ公開）・認定の担当への注記は Submission 2 から変えていない。
- Partner Center の操作は、施主がサインインした Chromium を開発の席が CDP で動かして行った。サインインは施主の手で、最後のボタンは施主の「全部任せる」の下で開発の席が押した。
- **確かめていないこと**: 認定の結果。WACK（この版では走らせていない）。パッケージ登録下の起動。ストアが署名した包みでの更新（1.1.0 → 1.2.0）。記録は gate-proofs 第 237 節。

### 公開（同日・GitHub Issue #886）

- 施主から「リリースされたよ」の知らせがあり、22:14（JST）に Partner Center の製品の概要を読んだ。「Congrats! Your product is now updated.」「Your latest product is now available on Microsoft Store.」で、Store presence は「Submission 3: Last modified on 12/13/2026」。提出（19:34）から 2 時間 40 分以内に認定と公開が済んだ（公開された時刻そのものは見ていない）
- WACK はこの版では走らせていない。ADR 0035 の planned（WACK の合格）は変えていない
- **確かめていないこと**: ストアの公開カタログの更新の時刻と掲載の文。配られている包みの版。ストアが署名した包みでの更新（1.1.0 → 1.2.0）とインストール・起動。記録は gate-proofs 第 242 節

## 2026-12-14 の 1.3.0 更新候補（GitHub Issue #1048・#1055）

公開中の 1.2.0 と区別する。1.3.0 は未提出。[変更点](../release/1.3.0.md)・[日本語原稿](listing-ja.md)・[英語原稿](listing-en.md)を更新。既存の掲載画像は変更していない。

| 依存順・詳細ペインの IME・補完表示の修正後（b40b368） | SHA-256 |
| --- | --- |
| `out/msix/NeNeLedger_1.3.99.0_x64.msix` | `32bab1215960b928120eb13a73b656efd8e577778f2af4d5698b3813ab833135` |
| `dist/nene-ledger-1.3.0-windows-x86_64.zip` | `be52f460dbc658d8793708b8dca23220d1e2031465b7972cece69ebc7a9ab943` |
| 上の両方の `nene-ledger.exe` | `fe55c77dad594750e533a9cf5c5b6182091e0f1bc3feb5c5e6a9c4a47c0c86d4` |

- ビルド・内容の検査・Windows の exe の自動操作は [gate-proofs 第324節](../quality/gate-proofs.md) に記録。Store 版との同一 Identity の開発登録は行っていない。
- 2026-12-14 に施主が更新候補で詳細ペインの日本語 IME と式の補完候補を再確認し、両方とも良好（#1059）。公開タグは別途判断する（ADR 0032）。
- Store は別の検証環境で登録下の起動と管理者権限での WACK を確認し、提出の直前に MSIX のハッシュを照合する。再構築時は再測定する。GitHub Release の ZIP はタグから CI が別に作るため、公開後に添付のハッシュで照合する。

## 2026-12-15 の GitHub 正式公開（GitHub Issue #1061）

[1.3.0 の公開 ZIP](https://github.com/hideyukiMORI/nene-ledger/releases/tag/v1.3.0) の SHA-256 は `566f489ea152b7f9e54c1c5d542065b0f495fabb6f5fe56745ca1a7011342d40`。上表は手元で作った候補。Store 提出用の MSIX は上表のまま。公開時点で Store の 1.3.0 は未提出。詳細は [gate-proofs 第325節](../quality/gate-proofs.md)。

## 2026-12-15 の 1.3.0 WACK（GitHub Issue #1063）

更新候補の MSIX（1.3.99.0 x64、SHA-256 `32bab1215960b928120eb13a73b656efd8e577778f2af4d5698b3813ab833135`）を検査。**総合 WARNING**。24 項目中 22 項目が PASS。1.1.0 と同じ 2 件が残った。

| 検査 | 判定 | 内容 |
| --- | --- | --- |
| DPIAwarenessValidation（必須） | WARNING | exe を処理できず、DPI 非対応と判定。起動時に設定する Per-Monitor V2 と、検査が見る宣言については 2026-12-08 の記録を参照。 |
| ブロック済みの実行可能ファイル（任意） | FAIL | CreateProcessW と cmd.exe への参照を検出。 |

同一 Identity の Store 版を残したままパッケージファイルを指定して検査できた。開発登録下での起動と署名済み更新の検証は別に残る。Store 未提出。過去の認定結果は今回の合格を保証しない。[gate-proofs 第326節](../quality/gate-proofs.md) に検証記録を残した。

## 2026-12-15 の 1.3.0 提出（GitHub Issue #1065）

00:29:37 JST に NeNe Ledger（9NWL80964HVB）の Submission 4 を Partner Center で送信。「Update in certification」を確認した。確認時点の公開版は Submission 3（1.2.0）。認定を通過すると公開を開始する設定を維持した。

- 直前の WACK と同じ NeNeLedger_1.3.99.0_x64.msix を提出。旧版と同じ Windows.Desktop、最小版 10.0.17763.0。保存後の候補は 1.3.99.0 x64 のみで Validated。
- [日本語](listing-ja.md)・[英語](listing-en.md)とも説明（制限を含む）、新機能、機能一覧の4件目を更新。短い説明と他の機能は原稿と一致。掲載画像は各5枚を維持。検索語は変更していない。
- 価格・配信地域・製品のプロパティ・年齢区分・提出オプションは変更なし。runFullTrust の承認が必要との警告に対し、既存の理由を確認。認定担当者向けの注記も維持した。
- 認定結果、公開カタログへの反映、署名された更新の動作は未確認。[検証記録 第327節](../quality/gate-proofs.md)。

### 1.3.0 の公開確認（2026-12-15・GitHub Issue #1068）

01:15 JST に Microsoft Store の日本・米国の公開カタログで NeNe Ledger（9NWL80964HVB）の 1.3.99.0 x64 を確認した。両言語の説明（制限を含む）と短い説明が提出原稿と一致した。認定完了・配信開始の正確な時刻は未確認。WACK は第326節の WARNING のまま。端末への更新と起動は別途確認が必要。[検証記録 第328節](../quality/gate-proofs.md)。

## 1.4.0 更新候補と6言語の掲載準備（2026-12-15、GitHub Issue #1386）

候補作成時点の機能は `5e7d965` まで。[変更点](../release/1.4.0.md)と[検証記録 第487節](../quality/gate-proofs.md)を参照。当時の公開版は 1.3.0。バージョン以外の Identity、Application、対象 OS と runFullTrust は従来どおり。

| 検査したファイル | SHA-256 |
|---|---|
| `out/msix/NeNeLedger_1.4.99.0_x64.msix` | `c5ed7cd84de0dc1cb8792523c8bcab50e5ae3d35102958f5fc097e1527ecfb75` |
| `dist/nene-ledger-1.4.0-windows-x86_64.zip` | `54bae8830e156f509c99e9f244fca1ec86e8453ef69b46428cc30658129016f0` |
| 両方の `nene-ledger.exe` | `0533b4ef175d3d2adaabede1d5b2faeae6ab3651904c916e51de542ed7d5d3ef` |

### 掲載原稿と Windows の実画面

パッケージが宣言する6言語のうち、既存の日本語・英語を更新し、4言語を追加する候補。Partner Center は未変更。追加の4言語は母語話者の校閲前。ストア説明欄には現在の制限も含める。画像の説明は各原稿の末尾に番号順に置いた。

| 言語 | 原稿 | 画像 01〜04 | 設定 |
|---|---|---|---|
| ja-JP | [日本語](listing-ja.md) | [4枚](screenshots/1.4.0/ja/) | ja |
| en-US | [English](listing-en.md) | [4枚](screenshots/1.4.0/en/) | en |
| zh-CN | [简体中文](listing-zh-hans.md) | [4枚](screenshots/1.4.0/zh-hans/) | zh-hans |
| zh-TW | [繁體中文](listing-zh-hant.md) | [4枚](screenshots/1.4.0/zh-hant/) | zh-hant |
| ko-KR | [한국어](listing-ko.md) | [4枚](screenshots/1.4.0/ko/) | ko |
| es-ES | [Español](listing-es.md) | [4枚](screenshots/1.4.0/es/) | es |

1. [Microsoft の MSIX 掲載手順](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/add-and-edit-store-listing-info)に従い、アプリ概要の言語の追加・削除で対象を確認。各言語で予約済みの製品名、説明、短い説明、新機能、機能、検索語を確認する。
2. [画像の要件](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/screenshots-and-images)に沿って各言語のデスクトップ欄にその言語の PNG と説明を順に設定。前回の画像を差し替える場合は重複や他言語の混在を確認する。掲載言語の追加に合わせて販売地域や価格を変える必要はない。
3. 提出前に MSIX の SHA-256 を照合し、管理者の PowerShell で `tools/wack.ps1 -Package <MSIXのパス>` を実行する。総合判定と各項目を確認する。1.3.0 の検査結果はこの版に適用しない。別環境での登録起動、署名済み更新は未確認。公開タグの作成、提出は別途判断する。

撮影条件は 1366×768、neutral-light、110%、詳細4行。架空の商品表は[日本語](screenshots/products.csv)・[英語](screenshots/en/products.csv)と、追加言語は画像と同じ場所の products.csv。01 は起動直後、02 は F1 で `:hide 3-4` を実行し数量列の見出しを選択、03 は `:calc`、04 は Esc 後に `:transform 6 date ymd compact` のプレビュー。未適用のまま取り消して閉じた。

## 1.4.0 更新候補の WACK（2026-12-15、GitHub Issue #1388）

上記の 1.4.99.0 x64 を管理者権限で検査した。総合 **WARNING**。24 件中 22 件が PASS。1.3.0 と同じ2項目で注意が残り、任意項目の検出内容が1つ増えた。

| 検査 | 結果 | 内容 |
|---|---|---|
| DPIAwarenessValidation（必須） | WARNING | exe を処理できず DPI 非対応と判定。実行時の DPI 設定については前版の記録を参照。 |
| ブロック済みの実行可能ファイル（任意） | FAIL | 前版の CreateProcessW、cmd.exe に加えて dNX を報告。追加分は例外処理用アドレスのバイト列に一致し、誤検出の可能性が高い。 |

[検証記録 第488節](../quality/gate-proofs.md)。過去の認定と今回の検査は、今回のストア認定を保証しない。検査時点の Store 版は 1.3.99.0。検査には候補の開発登録・署名後の更新・提出を含めていない。

## 1.4.0 の公開確認（2026-12-15、GitHub Issue #1390）

[Microsoft Store](https://apps.microsoft.com/detail/9NWL80964HVB) の公開カタログで、日本・米国・中国・台湾・韓国・スペインの6地域に Windows x64 用パッケージ `1.4.99.0` が掲載されていることを確認した。各地域で該当言語の説明、短い説明、スクリーンショット4枚を確認した。個々の端末への更新時期はこの確認からは分からない。

[1.4.0 の変更点](../release/1.4.0.md)には、表示行の集計や列の検査の操作例がある。

## GitHub Releases 1.4.0（2026-12-15、GitHub Issue #1392）

[正式版 v1.4.0](https://github.com/hideyukiMORI/nene-ledger/releases/tag/v1.4.0) は [Release ワークフロー](https://github.com/hideyukiMORI/nene-ledger/actions/runs/49565284314) がタグから構築した。公開 ZIP の SHA-256 は `108ce35539a1fe42aef95310058d714176429903d47581006e512dfc386bce11`。上の候補作成時のハッシュは手元の ZIP 用。

公開 ZIP を取得し、配布した SHA-256 との一致と ZIP の整合性を確認した。候補と同じ11ファイルを収録し、実行ファイル以外の10ファイルはバイト単位で一致した。実行ファイルは候補とバイト列が異なり、公開版の PE ヘッダーで x64 を確認した。

## 1.5.0 更新候補（2026-12-16、GitHub Issue #1397）

[変更点](../release/1.5.0.md)と[照合記録](../quality/gate-proofs.md)第491節。未提出。MSIX は Store 用の未署名パッケージ。ZIP はローカルの候補であり、タグから作る公開 ZIP のハッシュは公開時に別途確認する。

| 候補 | SHA-256 |
|---|---|
| `out/msix/NeNeLedger_1.5.99.0_x64.msix` | `6c522c9712036df790ad40d692f2077ad904c88e9ed2f81cd65cd083e5ddc07a` |
| `dist/nene-ledger-1.5.0-windows-x86_64.zip` | `f59d2134a9f566f08263e6b1931f082f6aa8b17c1383ad9b5159fe1c241b3b68` |
| 両方の `nene-ledger.exe` | `ccf95a31f40a49e85585c45503d81f3527496ff034cb8f85a4ecf27f173ea124` |

| 言語 | 原稿 | 画像 01〜04 | 設定 |
|---|---|---|---|
| ja-JP | [日本語](listing-ja.md) | [4枚](screenshots/1.5.0/ja/) | ja |
| en-US | [English](listing-en.md) | [4枚](screenshots/1.5.0/en/) | en |
| zh-CN | [简体中文](listing-zh-hans.md) | [4枚](screenshots/1.5.0/zh-hans/) | zh-hans |
| zh-TW | [繁體中文](listing-zh-hant.md) | [4枚](screenshots/1.5.0/zh-hant/) | zh-hant |
| ko-KR | [한국어](listing-ko.md) | [4枚](screenshots/1.5.0/ko/) | ko |
| es-ES | [Español](listing-es.md) | [4枚](screenshots/1.5.0/es/) | es |

各言語の画像と同じ場所に架空の在庫表2か月分を収録。Windows 120 DPI、1560×940、neutral-light、110%、詳細4行。01 は11月の表、02 は同じ表の左右分割、03 は12月と11月の同期、04 は上下分割。日本語以外の掲載文は母語話者による校閲前。

WACK は管理者権限がなく未実施。提出前に対象のハッシュを確認し、管理者 PowerShell で `tools/wack.ps1 -Package <MSIXのパス>` を実行して XML の総合結果と項目別結果を確認する。インストール済みの Store 版からの更新は未確認。

## 1.6.0 更新候補（2026-12-16、GitHub Issue #1405）

[変更点](../release/1.6.0.md)と[第498節](../quality/gate-proofs.md)を参照。Store 用の版は 1.6.99.0、製品の版は 1.6.0。新機能欄は [日本語](listing-ja.md)・[英語](listing-en.md)・[韓国語](listing-ko.md)・[スペイン語](listing-es.md)・[簡体字](listing-zh-hans.md)・[繁体字](listing-zh-hant.md) で、照合、例外出力、条件再利用、保存前確認と照合上限を案内する。画像は1.5.0の分割表示などを紹介する各4枚を継続利用。新しい照合画面の画像と母語話者による文面確認は未実施。

候補作成時は管理者権限がなく WACK 未実施。後続の検査結果は次節を参照。Store 版からの更新も未確認。提出・公開は含めない。

## 1.6.0 更新候補の WACK（2026-12-16、GitHub Issue #1423）

候補作成後、管理者権限で 1.6.99.0 x64 を検査した。総合 **WARNING**。必須13件は PASS 12・WARNING 1、任意11件は PASS 10・FAIL 1。1.4.0 と同じ2項目に指摘が残った。

- 必須の DPIAwarenessValidation はバイナリを処理できず DPI 非対応と判定。配布版を起動して調べたウィンドウは 120 DPI で Per-Monitor V2 が有効だった。
- 任意の「ブロック済みの実行可能ファイル」は CreateProcessW、cmd.exe、DnX を報告。DnX は例外処理用のアドレスの一部と一致した。

[検証記録 第499節](../quality/gate-proofs.md)。Store 版からの更新、申請、認定は今回の検査に含まない。

## 1.7.0 更新候補（2026-12-18、GitHub Issue #1471）

[変更点](../release/1.7.0.md)と[検証記録 第522節](../quality/gate-proofs.md)を参照。未提出。公開中の版は、Microsoft Store が 1.6.0、GitHub Releases が 1.4.0。ZIP は手元の候補で、タグから作る公開 ZIP のハッシュは公開時に別に確かめる。

| 候補 | SHA-256 |
|---|---|
| `out/msix/NeNeLedger_1.7.99.0_x64.msix` | `71b4f420a44375eff18f2318dcb9ddae7ae1d169645a7d71cfd3a0c112a18638` |
| `dist/nene-ledger-1.7.0-windows-x86_64.zip` | `28e0527d7c97a0fa349ca9c75281ee1c466fe964a129337df9fd6532931faaf4` |
| 両方の `nene-ledger.exe` | `6ea8902122f7b82363de9af13a16b4f86e4b612b7f4180ed7aae7b34763726b7` |

| 言語 | 原稿 | 画像 01〜04 | 設定 |
|---|---|---|---|
| ja-JP | [日本語](listing-ja.md) | [4枚](screenshots/1.7.0/ja/) | ja |
| en-US | [English](listing-en.md) | [4枚](screenshots/1.7.0/en/) | en |
| zh-CN | [简体中文](listing-zh-hans.md) | [4枚](screenshots/1.7.0/zh-hans/) | zh-hans |
| zh-TW | [繁體中文](listing-zh-hant.md) | [4枚](screenshots/1.7.0/zh-hant/) | zh-hant |
| ko-KR | [한국어](listing-ko.md) | [4枚](screenshots/1.7.0/ko/) | ko |
| es-ES | [Español](listing-es.md) | [4枚](screenshots/1.7.0/es/) | es |

1.6.0 から変えるのは、新機能、製品の機能、画像 4 枚とその説明。日本語と英語は、説明と現在の制限も変える。画像は 1560×940、neutral-light、110%、詳細 4 行。01 は12月の在庫表、02 は12月と11月の同期、03 は取引先と月ごとの集計、04 は検査の結果を分けて書き出す前の確認。03 と 04 は架空の売上表（画像と同じ場所の sales.csv）を使う。日本語以外の掲載文は母語話者による校閲前。

WACK は管理者権限が要るので未実施。提出前に MSIX のハッシュを確認し、管理者の PowerShell で `tools/wack.ps1 -Package <MSIXの絶対パス>` を実行する。Store 版からの更新は未確認。

### 作り直した候補（2026-12-18、GitHub Issue #1495）

上の候補の後に main へ入った手順のグループ集計の段（#1467）と直し 9 つ（#1476・#1480・#1482・#1485・#1487・#1489・#1491・#1499・#1501）、列全体を選んだときの Ctrl+Shift+Insert（#1497）を含めるため、main `7e200d9` から作り直した（最初は `a22c959` で作り、#1503 で作り直して同じフォルダに上書きした）。版は同じ 1.7.0（MSIX は 1.7.99.0）。リリースノートと日本語・英語の掲載文は #1493 で今の main に合わせた（「グループ集計はまだ手順に入らない」を消した）。未提出。上と下のどちらを WACK と提出に使うかは施主が決める。

| 候補 | SHA-256 |
|---|---|
| `out/msix/NeNeLedger_1.7.99.0_x64.msix` | `49fbb9e0b119eb3a39aaf68fe8af0c9fece657eb5b34fcf2786d7657f861fc67` |
| `dist/nene-ledger-1.7.0-windows-x86_64.zip` | `62aa6ec2efeca4bcd5919866abfa49b164dae605c7bec16d8158620dd7e5bd61` |
| 両方の `nene-ledger.exe` | `1abd169663f51f0d3ec6c577428852b693ff777917d8086e2bfa13ea82edf7fb` |

施主の手元の置き場は `Downloads\NeNeLedger-1.7.0-candidate-2\`（包み・ZIP・`wack.ps1`・掲載文 6 言語・画像・`SHA256SUMS.txt`）。前の候補のフォルダは残した。

## 1.7.0 の WACK と提出（2026-12-20、GitHub Issue #1506）

21:17:22 JST に Submission 7 を Partner Center で認定に提出した。開き直した画面の表示は「Update in certification」。公開中の版は Submission 6（1.6.0）のまま。

- 包みは作り直した候補の `NeNeLedger_1.7.99.0_x64.msix`（SHA-256 `49fbb9e0b119eb3a39aaf68fe8af0c9fece657eb5b34fcf2786d7657f861fc67`）。Partner Center で Validated。1.6.99.0 は保存のときに外れた。
- WACK は総合 **WARNING**。必須 13 件は PASS 12・WARNING 1、任意 11 件は PASS 10・FAIL 1。指摘は 1.6.0 と同じ 2 項目（DPIAwarenessValidation と「ブロック済みの実行可能ファイル」）。DnX の指摘は出なかった。
- 6 言語の掲載文と画像 24 枚を、掲載 CSV のフォルダ取り込みで差し替えた。保存後に書き出し直した CSV は、文の全項目が原稿と一致（改行の形と前後の空白を除く）。画像は取得し直して 24 枚ともバイト列が一致した。
- 価格と配信地域・製品のプロパティ・年齢区分・提出オプションは変えていない。**公開は手動**（認定の後に Publish now を押すまで公開されない）。runFullTrust の承認が要るという注意は前の版と同じ。
- 確かめていないこと：認定の結果、公開、Store 版からの更新。[検証記録 第537節](../quality/gate-proofs.md)。

## 1.7.0 の公開確認（2026-12-23、GitHub Issue #1511）

施主から、1.7.0 が Microsoft Store で公開されたと報告があった。2026-12-23 23:38 JST に [Microsoft Store](https://apps.microsoft.com/detail/9NWL80964HVB) の公開カタログを読み、日本・米国・中国・台湾・韓国・スペインの 6 地域に Windows x64 用パッケージ `1.7.99.0` が掲載されていることを確認した。各地域で該当言語の掲載と画像 4 枚が返り、カタログの最終更新は 2026-12-23 23:28 JST（14:28 UTC）だった。

確かめていないこと：掲載文と画像の中身が原稿と同じか、Store からのインストール、Store 版 1.6.0 からの更新、個々の端末への更新時期。[検証記録 第538節](../quality/gate-proofs.md)。

## GitHub Releases 1.7.0（2026-12-23、GitHub Issue #1513）

[正式版 v1.7.0](https://github.com/hideyukiMORI/nene-ledger/releases/tag/v1.7.0) は、施主の指示で main `55f85c0` に打ったタグから [Release ワークフロー](https://github.com/hideyukiMORI/nene-ledger/actions/runs/51360990979) が構築した。Store に出した包みの元の `7e200d9` からこのタグまでの差は文書だけ。公開 ZIP の SHA-256 は `09c7001a517a15ac512eeee1c5ff76eb2acbddb25bcd87bcc6daa266ce0144e1`。上の候補のハッシュは手元の ZIP 用。

公開 ZIP を取得し、配布した SHA-256 との一致と ZIP の整合性を確認した。候補と同じ 11 ファイルを収録し、実行ファイル以外の 10 ファイルはバイト単位で一致した。実行ファイルは候補とバイト列が異なり、公開版の PE ヘッダーで x64 を確認した。公開 ZIP の実行ファイルの起動は確かめていない。[検証記録 第539節](../quality/gate-proofs.md)。

## 1 枚目の差し替えの候補（2026-12-30、GitHub Issue #1551）

Partner Center の過去 1 か月（2026-12-30 に読んだ）で、Store ページのビュー 102 に対しインストールは 4（3.92%）だった。今の 1 枚目は窓の左上に小さな表があり、右 3 分の 2 が空白になっている。施主の決定で、先頭の 0・13 桁の番号・`1-2` が大きく見える実画面を 1 枚目に置く。2026-12-30 18:28 JST に Submission 8 として認定に提出した（下の「提出」）。

| 言語 | 画像 | 見本 |
| --- | --- | --- |
| ja-JP | [lead/ja/01.png](screenshots/lead/ja/01.png) | [items.csv](screenshots/lead/ja/items.csv) |
| en-US | [lead/en/01.png](screenshots/lead/en/01.png) | [items.csv](screenshots/lead/en/items.csv) |
| zh-CN | [lead/zh-hans/01.png](screenshots/lead/zh-hans/01.png) | [items.csv](screenshots/lead/zh-hans/items.csv) |
| zh-TW | [lead/zh-hant/01.png](screenshots/lead/zh-hant/01.png) | [items.csv](screenshots/lead/zh-hant/items.csv) |
| ko-KR | [lead/ko/01.png](screenshots/lead/ko/01.png) | [items.csv](screenshots/lead/ko/items.csv) |
| es-ES | [lead/es/01.png](screenshots/lead/es/01.png) | [items.csv](screenshots/lead/es/items.csv) |

- 撮影：公開中の 1.7.0 の ZIP の `nene-ledger.exe`（SHA-256 `1abd169663f51f0d3ec6c577428852b693ff777917d8086e2bfa13ea82edf7fb`）を、施主の機械の Windows で、設定を一時のフォルダに替えて起こした。窓は 1560×940、配色は `neutral-light`、拡大 200%、詳細ペインは閉じる、表示言語は掲載の言語。見本（架空の商品 11 行・6 列）を開いた直後を `tools/winui.ps1` の `shot:` で撮った。列の幅は変えていない。画像は加工していない。撮影に使った見本は BOM 付きの UTF-8・CRLF で、リポジトリの写しは git の設定で改行が LF になる。
- Microsoft の[画像の要件](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/screenshots-and-images)は、画面写真にロゴ・アイコン・宣伝の文言を足さないことを求めている。伝えたいことは説明の欄（200 字以内）に書く。表計算ソフトで開いた姿との見比べの絵は、画面写真には入れない。
- 並び：この 1 枚を先頭に置き、今の 4 枚（[1.7.0](screenshots/1.7.0/)）を 2〜5 枚目に残す。

1 枚目の説明の案（各 200 字以内）：

| 言語 | 説明 |
| --- | --- |
| ja | 先頭の 0 も、13 桁の番号も、1-2 のような値も、書いてあるとおりに開きます。数や日付に変えません。 |
| en | Leading zeros, 13-digit codes and values like 1-2 open exactly as written. Nothing is turned into a number or a date. |
| zh-hans | 开头的 0、13 位的编号、1-2 这样的值，都按原样打开，不会变成数字或日期。 |
| zh-hant | 開頭的 0、13 位的編號、1-2 這樣的值，都照原樣開啟，不會變成數字或日期。 |
| ko | 앞자리 0, 13자리 번호, 1-2 같은 값을 적힌 그대로 엽니다. 숫자나 날짜로 바꾸지 않습니다. |
| es | Los ceros iniciales, los códigos de 13 cifras y valores como 1-2 se abren tal como están escritos. Nada se convierte en número ni en fecha. |

確かめていないこと：説明の中国語・韓国語・スペイン語は母語の人の校正を受けていない。150% や 125% の画面での見え。Windows 版 1.7.0 は拡大 110%・150% では 13 桁の列が省略（`…`）されて開き、200% では全部見えた（原因は調べていない）。

提出（2026-12-30、施主の「GO」の下で統合の席が Partner Center を操作した）：

- 18:28:58 JST に Submission 8 を認定に提出した。提出の後の表示は「製品の更新プログラム: 認定中」。公開中は Submission 7（1.7.0）のまま。
- 変えたのは Store 登録情報だけ。パッケージ（`NeNeLedger_1.7.99.0_x64.msix`・Validated）・価格と提供の状況・プロパティ・年齢区分・申請オプションは「変更なし」。
- 掲載は、下書きから書き出した CSV の画面写真と説明を 1 つずつ後ろへずらし、先頭に新しい画像と説明を入れて、フォルダの取り込みで入れた。画像は CSV に `<フォルダ名>/<ファイル名>` の形で書く（ファイル名だけでは「この .csv ファイルを処理できませんでした」で断られた）。
- 照合：保存後に書き出し直した CSV と取り込んだ CSV の差は、6 言語の `DesktopScreenshot1`（手元の道筋が Partner Center の URL に替わった）の 6 か所だけ。`DesktopScreenshot2`〜`5` は前の `1`〜`4` の URL と同じ、説明は 5 つとも原稿と同じ。
- 公開の方法は「[今すぐ公開] を選択するまで、この提出物を公開しない」が選ばれているのを、提出の前に申請オプションのページで読んだ。
- 確かめていないこと：Partner Center に入った 6 枚の画像のバイト列が原本と同じか（取得し直せなかった）、認定の結果、公開。

## 提出のときの公開の方法（2026-12-30、GitHub Issue #1556）

🔴 **Microsoft Store への提出は、申請オプションの公開の方法を「認定が通ったらすぐ公開」にして出す（施主の決定・2026-12-30）。**

- 理由：「[今すぐ公開] を選択するまで、この提出物を公開しない」で出した提出は、認定が通っても知らせのメールが来なかったことがある（施主の実体験）。気づかないまま公開待ちで止まる。
- 提出の前に、申請オプションのページでこの設定になっているのを読んで、記録に書く。前の提出の設定が引き継がれるので、Submission 8 の次の提出では必ず切り替える。
- Submission 8（1 枚目の差し替え・2026-12-30 提出）は「[今すぐ公開] を選択するまで公開しない」のまま認定に入っている。メールを待たず、Partner Center の概要を見に行き、通っていたら [今すぐ公開] を押す。2026-12-30 の夜の時点では「認定中」。
