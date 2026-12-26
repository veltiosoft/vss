---
title: 既存サイトの URL と公開範囲を保って移行する
description: 原稿と静的ファイルの対象を限定し、移行前後の出力を比較する手順です。
---

# 既存サイトの URL と公開範囲を保って移行する

## 移行前の出力を保存する

最初に移行前の公開ファイル一式をサイトの外へ保存します。
vss はビルドごとに出力先を作り直すため、比較用のファイルは `dist/` の外に置きます。
公開 URL の一覧がある場合は、記事、固定ページ、タグ、フィードの比較に使えます。

## 公開原稿と静的ファイルを指定する

次の例は `src/content/` と `pages/` にある Markdown をサイトのルートから公開します。
両方のディレクトリを用意し、`vss.toml` に設定を追加します。
同名のテーブルがある場合は既存のテーブルに設定をまとめます。

```toml
base_url = "https://example.org"
static = { directory = "public", exclude = ["models", "studies"] }

[build]
content_roots = ["src/content", "pages"]
pretty_urls = true
protect_dist = true
sitemap = true

[build.posts]
directory = "posts"
author = "Editor"

[build.feed]
enable = true
by_tag = true
```

`base_url` と `author` は公開先と著者に合わせます。
`public/` には公開するファイルを置きます。
この例では `public/models/` と `public/studies/` をコピーしません。
下書きの画像も静的ファイルとしてコピーされるため、非公開の画像は公開対象から外します。

`src/content/posts/hello.md` を次の内容で作成します。

```markdown
---
title: 初めての記事
date: "2026-08-09"
tags: [news]
draft: false
---

## はじめに

サイトを移行しました。
```

`layouts/default.html` と `layouts/tags/default.html` があることを確認します。
`vss new` で生成したサイトでは両方のテンプレートを使えます。
一覧を置く場合は `pages/posts/index.md` と `layouts/posts/index.html` を用意して、記事を `{{#posts}}` と `{{/posts}}` の間で表示します。

## 移行前後の出力を比較する

```sh
vss build
vss serve --port 8080
```

ビルドに失敗した場合、直前の出力が残ります。
コマンドの成功を確認してから `dist/` と保存したファイルを比較します。

| 確認対象 | この例で期待する結果 |
| --- | --- |
| 記事の URL | `dist/posts/hello/index.html` があり、`http://127.0.0.1:8080/posts/hello/` で読める |
| 公開ページ | 以前の URL、内部リンク、画像、見出しへのリンクが同じ内容を指す |
| 記事とタグ | 公開日、著者、並び順が一致し、`/tags/news/` から記事に移動できる |
| XML | `/feed.xml`、`/feeds/tags/news.xml`、`/sitemap.xml` の URL が公開先を指す |
| 公開範囲 | 除外したパス、古いファイル、下書きが出力に含まれない |

開発サーバーを起動したまま記事を `draft: true` にして保存し、記事のページ、一覧の項目、フィードの項目、サイトマップの URL が消えることを確認します。
そのタグを使う公開ページがなくなると、タグページも消えます。
確認後に原稿を元に戻します。

ブラウザーでは狭い画面と広い画面で、表、コード、リンク、画像の表示を確認します。
キーボードだけでナビゲーションや目次を操作し、JavaScript を使うページはスクリプトの読み込みと操作結果も確認します。

## 配信環境での確認

配信先と同じローカル環境や検証用の配信先があれば、末尾のスラッシュ、ディレクトリの `index.html`、存在しない URL の 404 応答を確認します。
`robots.txt`、ページ内の `noindex`、応答の `X-Robots-Tag` が想定した公開範囲と一致するかも確認します。
ホストが追加するヘッダーやリダイレクトは、生成したファイルだけでは判定できません。

[クックブックに戻る](./cookbook.html)
