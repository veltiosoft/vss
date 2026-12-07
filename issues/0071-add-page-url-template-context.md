# ページ自身の URL をテンプレートへ渡せるようにする

- Created: 2026-12-07
- Completed: YYYY-MM-DD
- Branch: `feature/add-page-url-template-context`
- Polished: YYYY-MM-DD
- 状態: 未着手
- ラベル: `enhancement`, `migration`
- 元 issue: なし（ローカル起票）

## 目的

ページごとの正規 URL（canonical URL）を共通のテンプレートから指定できるようにする。
記事やタグを追加するたびに URL を手書きしたり、ビルド済み HTML に後から canonical を挿入したりせずに済むようにしたい。

## 現状

`src/subcommand_build.rs` の `RenderContext` と `TagPageContext` は `base_url` を持つが、表示中のページ自身の URL は持たない。
`vss 2026.11.2` で通常ページとタグページのテンプレートを確認すると、記事一覧の各項目からは `/posts/example/index.html` を参照できるが、テンプレートの最上位からはページ自身の URL を参照できなかった。
`v2026.11.3` の該当実装に差分はない。

`tsurutatakumi.info` の文字絵版では、ビルド後に生成パスと `base_url` から canonical を組み立てている。

## 設計方針

- 通常ページとタグページの両方で、サイト内のページ URL と、`base_url` に基づく絶対 URL をテンプレートへ渡す。`page_url` と `canonical_url` は変数名の候補。
- `<link rel="canonical">` は vss が自動挿入せず、テンプレート側で出力を選べるようにする。たとえば 404 ページではタグを省ける。
- ページの出力パスや既存リンクの形式は、この issue では変更しない。`/index.html` と末尾スラッシュのどちらを公開 URL にするかは、[パーマリンクの方針（#62）](0062-add-pretty-urls.md) と整合させる。

## 完了条件

- [ ] トップ、固定ページ、記事、タグページで、テンプレートからそれぞれ自身の URL を取得できる。記事一覧の項目の URL と区別できる。
- [ ] 日本語を含むページやタグの URL が正しくエンコードされる。`base_url` にパスがある場合と未設定の場合の扱いを文書化し、出力をテストする。
- [ ] 共通テンプレートの利用例から、通常ページとタグページに正しい canonical タグを出力できる。既存のテンプレートの出力と、生成先や一覧リンクは変わらない。
