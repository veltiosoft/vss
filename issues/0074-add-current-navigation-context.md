# 共通ナビゲーションで現在のページを判定できるようにする

- Created: 2026-12-08
- Completed: YYYY-MM-DD
- Branch: `feature/add-current-navigation-context`
- Polished: YYYY-MM-DD
- 状態: 未着手
- 優先度: 未設定
- 担当者: 未割り当て
- ラベル: `enhancement`, `migration`
- 元 issue: なし（ローカル起票）

## 目的

複数のページで共通のナビゲーションを使いつつ、現在開いているページへのリンクだけに `aria-current="page"` を付けられるようにする。
レイアウトの複製、ブラウザー用 JavaScript、ビルド後の HTML 加工を必要としない形にしたい。

## 現状

[ページ URL のテンプレート変数（#71）](closed/0071-add-page-url-template-context.md) により、`src/subcommand_build.rs` の `RenderContext` と `TagPageContext` に `page_url` が渡る。
表示中のページと各ナビゲーションリンクを照合した結果は渡らない。
`vss 2026.12.0` で `posts/index.md` をビルドすると、`page_url` は `/posts/index.html` になる。共通のレイアウトに書いた `/posts/` へのリンクに `aria-current` は付かない。

`tsurutatakumi.info` の文字絵版は `scripts/site_output.py` の `enhance_html` でヘッダーのリンク先と現在の公開パスを比較している。

## 設計方針

- 設定に登録したメニュー項目に現在地フラグ（例：`is_current`）を添えてテンプレートに渡す案を検討する。vss はナビゲーションの HTML を固定せず、テンプレート側がフラグを使って `aria-current="page"` を出力する。
- 現在のページとの一致を対象とし、親セクションを自動で現在地扱いしない。たとえば `/posts/example/` で `/posts/` を現在のページとはみなさない。
- `/posts/` と `/posts/index.html` のような表記を同じページとして扱う条件を定める。照合は [パーマリンクの方針（#62）](closed/0062-add-pretty-urls.md) と整合させるが、この issue では出力先、リンク先、リダイレクトを変更しない。

## 完了条件

- [ ] トップ、固定ページ、記事、タグページで同じナビゲーションを描画でき、表示中のページに対応する項目だけを `aria-current="page"` として出力できる。
- [ ] メニューに対応項目がない場合や外部 URL だけの場合は現在地を出力しない。親セクションや同じ接頭辞の別ページを誤って現在地にしない。
- [ ] 末尾スラッシュと `index.html`、日本語を含むパス、同じページを指す項目が複数ある場合の照合規則を文書化し、1 つのナビゲーションで現在地が複数にならないことをテストする。
- [ ] `vss build` と `vss serve` で照合結果が一致し、機能を使わない既存テンプレートの出力を変えない。
