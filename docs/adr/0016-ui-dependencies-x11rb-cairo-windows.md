# ADR 0016 — 画面の依存は `x11rb`・`cairo-rs`・`windows` の 3 つだけ。入れるのは各クレートを作る Issue で、版は NeNeDocket と同じ所から測り直す

- 状態: 受理
- 日付: 2026-10-22
- Issue: #8
- 影響する規則: ARC-013 / RS-010 / CNF-002 / CNF-013 / CNF-014 / QLT-013。ADR 0002 / 0013 の実装の依存

## 文脈

ADR 0002 は X11 を `x11rb` ＋ `cairo-rs`、Windows を `windows`（Win32 ＋ Direct2D ＋ DirectWrite）で自前で描くと決めた。ADR 0013 は自前のタイトルバーと枠を決めた。NeNeDocket は `x11rb` 0.14・`cairo-rs` 0.22・`windows` で同じ形を作った（NeNeDocket CODING_RULES 第 5 節）。
Issue #7 で、当面 Windows の exe を組み立てないことになった。

## 決定

**画面の外部クレートは `x11rb`（X11 のプロトコル・純 Rust）・`cairo-rs`（`ImageSurface` への描画）・`windows`（Win32・Direct2D・DirectWrite・DWM）の 3 つだけにする。各クレートを作る Issue で 1 つずつ入れ、`deny.toml` の `allow`・CNF-013 の許可表・CODING_RULES 第 5 節を実測で更新する。**

1. `x11rb`（`default-features = false`・要る拡張だけ）: ui-x11 と adapters-x11。XDND・XIM・`_NET_WM_MOVERESIZE` も x11rb の要求で書く
2. `cairo-rs`（`default-features = false`）: ui-x11 だけ。`XlibSurface` / `XCBSurface` は `unsafe` が要るので使わない（CNF-002）
3. `windows`: ui-win32 と adapters-windows。使う機能（features）は最小にし、足すたびに理由を残す。`unsafe` は小さな関数ごとに `#[expect]` と `// SAFETY:`（ADR 0002）
4. **Windows のコードは、当面 `make lint-windows`（`x86_64-pc-windows-gnu` の clippy・exe を作らない）で型と lint だけを見る**（Issue #7）。実機の確認は経路が決まってからまとめて行い、それまで「Windows で動く」と書かない（QLT-013）
5. 版は導入の時点の最新から選び、`Cargo.lock` で固定する。NeNeDocket と版をそろえる必要は無いが、重複する版（`multiple-versions = "deny"`）が出たら導入の Issue で解く

## 強制

- **active（既存）**: CNF-013（表に無い外部クレートを中核・scan・store で拒む。ui と adapters は ADR と `deny.toml`）・CNF-002・CNF-014・cargo-deny
- **planned**: 画面の実ファイルでの発火（最初の ui の Issue）

## 結果

- 得るもの: 依存が 3 つ（＋ 文字コードの 1 つ・ADR 0015）で止まる
- 失うもの: 文字の整形（結合文字・右から左）は OS 任せ（ADR 0002）
- 残る穴: `cairo-rs` は Linux で `libcairo2` を要する。配布の Issue で扱う

## 却下した選択肢

| 選択肢 | 却下の理由 |
| --- | --- |
| `winit` / `softbuffer` などで窓を抽象する | ADR 0002 で却下（依存の木・自前の窓の細部を持てない） |
| `windows-sys`（生の束縛）だけを使う | COM（Direct2D・DirectWrite・DWM）の `Drop` による解放が無く、`unsafe` が増える |
| 依存を今まとめて入れる | 使わない依存を先回りで入れない（`--deny license-not-encountered` で落ちる・ARC-013） |


## 実装補足：cairoが受け取れない文字を描画だけで隔離する（GitHub Issue #666）

- Unicodeの非文字（U+FDD0〜FDEFと各面の末尾FFFE/FFFF）は有効なUnicodeスカラー値でもcairoの文字APIが拒否する。UTF-8の原本を開くだけでX11版が終了することを実測した。
- 描画境界で非文字と埋込みNULを分け、通常文字は従来の文字描画へ渡す。受け取れない字は欠落を示す枠を直接描く。元の文字列・バイト位置・原本・編集値・コピー・保存は変更しない。
- 送り幅は既存CharAdvancesの未計測字と同じ半角/全角基準を用い、描画と選択範囲の幅計算を同じ境界へ集約する。セル表示だけの置換では、入力欄や題名などの生文字列を保護できないため、cairoへの文字列入力で処理する。
- これは字体の自動fallbackや文字の置換機能ではない。依存・unsafe区画・Windows描画は変更しない。


## 実装補足：既存字体に無い文字の限定的な代替（GitHub Issue #665）

- 基本字体Noto Sans CJK JPと既存cairo依存を維持し、基本字体でglyph 0になる文字だけgeneric sans-serifを試す。代替字体にも字が無ければ欠落の枠を描く。元文字列・文字コード・コピー・保存は変えない。
- 元のglyph配置が、各Unicodeスカラー値を単独変換したglyph index・x/y・累積送り幅・全体幅と一致するときだけ代替と幅補正を行う。cairo-rsが返さないクラスタ方向を、件数やUTF-8長から推測しない。不一致の複雑な配置は元のglyph列と幅を維持する。
- 欠落字の送りは既存CharAdvancesの半角/全角基準と量子化へ合わせる。代替字形は横方向に縮尺して送り幅を合わせるが、字形の張り出しはあり得るため既存のセルclipを維持する。描画と選択範囲の測定は同じglyph配置を使う。CharAdvancesへ渡す直接実測の字も同じ経路で測り、実測範囲内の欠落字だけカーソル幅が元の字体に残ることを防ぐ。
- これは一般の組版・双方向テキスト・絵文字列の合成を実装するものではない。通常文字のglyph配置、非文字の保護境界、Windows描画は維持する。依存・unsafe・設定形式は追加しない。
