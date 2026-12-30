# ADR 0056 — 暗い既定の配色を alloy-core にする

- 状態: 受理
- 日付: 2026-12-30
- Issue: #1549
- 影響する規則: ADR 0012（`system` の既定のうち、ダークの配色だけを置き換える）

## 文脈

設定が `theme = system` で OS が暗いモードのとき、ADR 0012 は配色の表の先頭のダーク（`ubuntu-aubergine`・濃い紫）を既定にしていた。
nene-nib と同じ既定を写したものだった。

NeNe Ledger を使うのは経理・EC などの事務の人が中心で、表のアプリは中立な色の方が入りやすい。`ubuntu-aubergine` は別の製品の
印象を連れてくる。施主が候補 6 つ（`ubuntu-aubergine`・`alloy-core`・`default`・`solarized-dark`・`arena-sunset`・`biolume-forest`）を
実物の窓で並べて比べ、`alloy-core`（濃い灰に橙の差し色）に決めた（2026-12-30）。

## 決定

1. **`system` の既定のダークは `alloy-core`。** ライトは `neutral-light` のまま（ADR 0012）。
2. **既定は名前で決め、配色の表の順に依らせない。** 表は nene-nib の 125 配色を順も値もそのまま写したもの（ADR 0012）で、順を変えない。
   `default_for` が名前を引く。名前が表に無ければ表の先頭を返す（今までの落ち先と同じ）。
3. **変えないもの。** 設定に名前で書いた配色（`theme = ubuntu-aubergine` を含む）、高コントラスト（A11Y-02）、`--theme`、配色の一覧の順。

## 帰結

- 設定の無い人と `theme = system` の人のうち、OS が暗いモードの人は、次の版から `alloy-core` で開く。紫に戻すには、配色の一覧で
  `ubuntu-aubergine` を選ぶ。
- nene-nib の既定とは、nene-nib が同じ変更を入れるまで食い違う。
- 宣伝の画面写真のうち暗い配色の物は、次に撮り直すときに `alloy-core` で撮る。
