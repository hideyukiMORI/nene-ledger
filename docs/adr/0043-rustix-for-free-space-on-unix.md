# ADR 0043 — Unix の空きは store が `rustix` の `statvfs` で読む

- 状態: 提案（施主の判断待ち・GitHub Issue #752）
- 日付: 2026-12-07
- Issue: #752（GitHub）
- 影響する規則: FR-007 / SAVE-02 / ARC-007 / ARC-013 / CNF-013 / QLT-010 / ADR 0006 / ADR 0025（施主の判断 6）/ ADR 0041（決定 6）

## 文脈

ADR 0025 の施主の判断 6 は「空きの事前の確認は依存を入れずに進める。`rustix` を足すかは M2 の終わりに決める」。M2 のコードの残りはこれだけになった。

- Windows は、書き始める前に保存先のボリュームの空きを確かめる（`GetDiskFreeSpaceExW`・GitHub Issue #515）
- Unix は、std に空きを読む口が無いので確かめない。書いている途中で尽きたら一時ファイルを消して止まる（原本は壊れない）
- M3 の一時ファイルへの退避（ADR 0041 の決定 6）は「書き出す前に、置き場の空きを確かめる」と決めていて、Unix でも同じ口が要る

確かめたこと（2026-12-07・この PR の枝）:

- `rustix`（1.1.6。同じ日に GitHub Issue #753 で勧告 RUSTSEC-2026-0486 の直った版へ上げた）は `x11rb` が連れてきて、既に `Cargo.lock` にあり、`fs` の機能つきで組み立てられている（`cargo tree -e features -i rustix`）
- store に直接の依存として足したときの `Cargo.lock` の差分は、store の依存の並びに `"rustix"` の 1 行だけ。新しく入るクレートは 0
- ライセンスは `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` で、`deny.toml` の `allow` を変えずに `make deny` が通る
- 2 MiB の tmpfs に 1,517,794 バイトの CSV を置いて `--resave` した。変える前は書いている途中で `Write(StorageFull)` で止まり、変えた後は書き始めずに「要る 1517794 バイト・空き 577536 バイト」と知らせる。どちらも原本のバイト列は元のまま・一時ファイルは残らない

## 決定（案）

**store が、Unix でだけ `rustix`（`fs` の機能）を直接の依存に持ち、`RenameReplacing::free_space` を `statvfs` で実装する。**

1. 読む値は `f_bavail × f_frsize`（今の利用者が使える分。管理者のための予約分は入れない）。読めない・掛け算があふれるときは `None`（確かめずに書く。今までと同じ）
2. 置き場は store の `rename_replacing.rs`。store は ARC-007 でファイルを読める区画で、Unix の置き換え（`rename`）の実装が既にここにある。Windows の実装は adapters-windows のまま
3. `rustix` の API は安全な関数で、`unsafe` を書かない（`unsafe` の 3 クレートは増えない・ADR 0006）
4. マニフェストは `[target.'cfg(unix)'.dependencies]` に書き、Windows の組み立てには入れない
5. 版は `x11rb` が連れてくるのと同じ版（いまは 1.1.6）に揃え、2 つの版を持たない（`deny.toml` の `multiple-versions = "deny"` が守る）

## 強制

- **active**（この PR で）: CNF-013 の表（`xtask` の `ALLOWED_DEPENDENCIES`）の store に `rustix` を足す。表に無い外部クレートは今までどおり落ちる
- **active**: store の `the_free_space_of_a_folder_is_read`（Unix の上で実際に読む）と、既にある `a_volume_without_room_is_refused_before_anything_is_written`
- **不能（レビュー事項）**: `rustix` の使い道を空きの読み取りの外へ広げていないか（写像・ロックなどは別の ADR）

## 結果

- 得るもの：Unix でも、空きが足りない保存を書き始める前に、要る量と空きを添えて断る。M3 の退避が同じ口を使える
- 失うもの：store の直接の依存が 1 つ増える（クレートの数は増えない）。`rustix` への勧告を、推移の依存としてではなく自分の依存として受ける（GitHub Issue #753 のように、使っていない関数への勧告でも `make deny` が落ちる。これは今も `x11rb` 経由で同じ）。`x11rb` が `rustix` の版を上げたら、store の版も合わせる手間が出る
- 残る穴：見積もりは原本の大きさで、書き換えの増分は入れない（Windows と同じ）。確かめた後にほかのプロセスが空きを使えば、書いている途中で尽きる（そのときは今までどおり一時ファイルを消して止まる）。割り当ての上限（quota）は `f_bavail` に映らないファイルシステムがある

## 却下した選択肢

| 選択肢 | 却下の理由 |
| --- | --- |
| 確かめないまま（今の形） | 大きなファイルで、数十秒書いてから空きが足りないと分かる。M3 の退避（ADR 0041 の決定 6）が Unix で決めたとおりに作れない |
| `libc` の `statvfs` を直に呼ぶ | `unsafe` が要り、store を `unsafe` の区画に足すことになる（ADR 0006 の改訂） |
| `df` を子プロセスで呼ぶ | 出力の形がシステムで違う。子プロセスを起こす経路を持たない方針に反する |
| adapters-x11 に置く | 合成ルートが置き換えを選ぶ 7 か所に、空きだけ別の実装を組み合わせる型が要る。名前（X11）と仕事（ファイルシステム）も合わない |
| `sysinfo`・`fs4` などの別のクレート | 新しいクレートが入る。`rustix` は既に入っている |

## 施主に尋ねること

1. `rustix` を store の直接の依存に足してよいか（推し：足す。新しいクレートは 0）
