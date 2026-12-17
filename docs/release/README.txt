NeNe Ledger
===========

大きな CSV / TSV を、開いた瞬間に表として見せ、触っていない所は 1 バイトも変えずに
直して保存する、Windows の表のエディターです。
この版でできること・まだのことは、GitHub のリリースの説明を見てください。

  https://github.com/hideyukiMORI/nene-ledger/releases

Microsoft Store からも入れられます（そちらは署名されていて、更新も自動です）。

  https://apps.microsoft.com/detail/9NWL80964HVB

■ 使い方
  1. この zip を好きなフォルダに展開します（インストールは要りません）。
  2. CSV ファイルを nene-ledger.exe の上にドラッグして落とすか、
     nene-ledger.exe を開いてファイルを選びます。samples フォルダに見本があります。
  3. F1（または Ctrl+Shift+P）で操作の一覧が開きます。右下の「F1 · Ctrl+Shift+P で操作の一覧」を押しても開きます。
     「キーの一覧を見る…」でキーの割り当てを、「このアプリについて…」で版とライセンスを見られます。
  4. 行を隠すには F1 で :hide 2-4 と入力し Enter。:show all で戻せます。
     Ctrl+S は非表示の行も保存します。表示中の行だけを別に残すには :save-visible を使います。
  5. 取り込み前の検査には F1 で :preset と入力して Enter。上下で規則を選び、Enter で確認画面へ。
     確認後、Enter で検査、Esc で中止します。見出しや対象列などの制限は checks/README.md にあります。
  6. F1 で「左右に分割する」か「上下に分割する」を選ぶと、同じ表の別の位置を見比べられます。
     「別のファイルを隣のペインで開く…」で別の表も開けます。▶ が付いた側が操作対象です。
     F11 で全画面と元の表示を切り替えます。全画面では上端にポインターを動かすとメニューが出ます。

■ 最初に開くとき
  この exe には電子署名がありません。Windows が「Windows によって PC が保護されました」と
  止めたら、「詳細情報」を押してから「実行」を押してください。

■ 主なキー
  Ctrl+F 検索 / Ctrl+H 置換 / F3 次を探す / F8 列の数が違う次の行へ /
  Ctrl+Z 元に戻す / Ctrl+Y やり直す /
  Ctrl+O ファイルを開く / Ctrl+S 保存 / Ctrl+Shift+S 名前を付けて保存 / Ctrl+N 新しい表 /
  Ctrl+C コピー / Ctrl+X 切り取り / Ctrl+V 貼り付け / F2 またはダブルクリックでセルを直す /
  Ctrl+Shift+U 詳細ペイン / F6 字を打つ先をセルと詳細ペインで替える /
  見出しのダブルクリックで列の名前を直す（Tab で隣の列の名前へ） /
  選んだ範囲の枠をドラッグで値を動かす（Ctrl を押しながらで写す）

■ ライセンス
  NeNe Ledger License 1.0（LICENSE を見てください）。使うのは自由・改変はクレジット必須・
  配布は無償に限る・販売は禁止・無保証です。
  使っている外部の部品の著作権表示は THIRD-PARTY-NOTICES.txt にあります。

■ 不具合の報告
  https://github.com/hideyukiMORI/nene-ledger/issues

--------------------------------------------------------------------------------

NeNe Ledger

A table editor for Windows that shows large CSV / TSV files instantly and saves edits
without changing a single byte of the rows you did not touch. See the release notes on
GitHub for what this version does and does not do yet. A signed build with automatic
updates is on Microsoft Store: https://apps.microsoft.com/detail/9NWL80964HVB

- Unzip anywhere (no installer). Drop a CSV file onto nene-ledger.exe, or open the exe
  and choose a file. Sample files are in the "samples" folder.
- F1 (or Ctrl+Shift+P, or clicking the hint at the bottom right) opens the command palette, including the key list and "About".
- In the F1 menu, type :hide 2-4 and press Enter to hide rows. Use :show all to restore them.
  Ctrl+S keeps hidden rows. Use :save-visible to save the visible rows to a separate file.
- Type :preset in the F1 menu and press Enter. Pick a set of checks and press Enter to review it.
  Press Enter again to run the checks or Esc to cancel. See checks/README.md for requirements.
- The exe is not code-signed. If Windows SmartScreen stops it, click "More info" and
  then "Run anyway".
- License: NeNe Ledger License 1.0 (see LICENSE): free to use, credit required for
  modified versions, redistribution only free of charge, no sale, no warranty.
  Third-party notices are in THIRD-PARTY-NOTICES.txt.
- Issues: https://github.com/hideyukiMORI/nene-ledger/issues


Compare two views with F1 > Split side by side or Split top and bottom.
Choose Open another file in the other pane to compare two files. Click a pane
to make it active (▶). Ctrl+S saves the active file. Press F11 to toggle full
screen. Move the pointer to the top edge to reveal the menu.

1.7.0
F1 で :group by 3; sum 6 を実行すると、列3の値ごとに行数と列6の合計を出します。
Enter で組の明細に移り、Esc で集計に戻ります。
検査の後に「検査の結果を2つのファイルに書き出す…」を選ぶと、正常な行と
要確認の行を分けて新規作成します。
「今の手順を保存する…」で保存した手順は、翌月の表で「手順を読み込んで当てる…」
から使えます。内容と件数を確認し、もう一度 Enter で当てます。
2つの表の照合は :match 1=1 2=2、保存前の確認は :save-summary です。

In F1, :group by 3; sum 6 counts rows for each value in column 3 and totals
column 6. Press Enter to see the rows in a group and Esc to go back.
After running checks, choose the command that writes the results to two files to
separate OK rows from rows that need review.
Save the current procedure and load it next month. Review the steps and
row counts, then press Enter again to apply them.
Use :match 1=1 2=2 to match two files and :save-summary to review changes.
