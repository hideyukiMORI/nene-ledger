# 取り込み前の確認用の規則

確認日 2026-12-15。取り込み先の最新のサンプルと照合し、見出しの設定と列順を先に確認してください。
各ファイルの2行目が確認日、3行目が出典です。規則を開いても Enter で実行するまでは検査しません。
エラーが表示されない場合でも、サービス側で取り込める保証はありません。

## 弥生会計の通常仕訳

[yayoi-journal.checks.txt](yayoi-journal.checks.txt) は [弥生会計の仕訳形式](https://support.yayoi-kk.co.jp/faq_Subcontents.html?page_id=18545)
の25列、見出しなし、識別フラグ2000・タイプ0の通常仕訳を対象にします。伝票や複数行仕訳には使用しないでください。

- 必須の取引日付、借方・貸方の科目、税区分、金額、摘要などの幅、決算の区分、付箋1などを確認します。
- 金額欄は桁区切りなしの整数表記を想定します。検査の正規表現では全角と半角を区別しないので、数字と日付の半角指定を別途確認してください。幅は Ledger の半角換算です。
- 25列すべての存在、日付の妥当性や会計期間、勘定科目の登録状況、貸借一致、税処理ごとの条件、文字コードは判定しません。

## Shopify の顧客 CSV

[shopify-customers.checks.txt](shopify-customers.checks.txt) は [公式サンプル](https://help.shopify.com/cdn/shopifycloud/product-knowledge/production/csv/customers_template_sample.csv)
の18列、先頭1行を見出しにする場合の部分検査です。[顧客のインポート手順](https://help.shopify.com/en/manual/customers/import-export-customers)も確認してください。

- 先頭4列と14、15、18列の見出しを照合し、配信同意と免税欄に入力があれば yes または no かを検査します。Email は見出しを確認し、空の値を許します。
- この規則は公式サンプルの綴り・大文字小文字・配置を使います。別の並びや列を減らしたファイルは、先に規則を合わせてください。アドレスの書式、同意の取得、文字コードやファイルサイズは検査しません。
