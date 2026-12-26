# ページ情報と新着記事をテンプレートに渡す

- Created: 2026-12-26
- Completed: 2026-12-26
- Branch: feature/add-page-context
- Polished: {YYYY-MM-DD}
- 状態: 解決済み
- 優先度: P2
- ラベル: `enhancement`, `migration`
- 元 issue: なし（ローカル起票）

## 目的

記事ディレクトリの既定値と公開 URL を使い、原稿の書き換えや生成後の一覧の切り詰めを省く。

## 現状

`src/subcommand_build.rs` の記事一覧は全件を対象とする。移行元の date、既定の著者、ページごとの canonical URL と現在位置は外部処理で補っている。

## 完了条件

- [x] 既存の front matter を優先して記事の対象、著者、日付を決定できる。
- [x] 全件と件数を制限した新着一覧を併用でき、下書きを含めない。
- [x] ページとタグで正規 URL と現在位置を参照できる。

## 解決方法

- `build.posts` で記事ディレクトリ、既定の著者、新着件数を指定する。明示した `is_post`、`author`、`pub_datetime` を優先する。
- [#71](0071-add-page-url-template-context.md) の `page_url` と `canonical_url` を共通レイアウトで利用する。`is_404` でルートの 404 ページを識別し、`build.html.mark_current` でナビゲーションの現在位置を示す。
- 実サイトの公開記事 38 件、ホームの新着 5 件、タグ一覧、404 以外の正規 URL を移行前と比較した。
