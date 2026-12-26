---
name: vss
description: vss で Markdown の静的サイトを作成、編集、ビルドするときに使う。vss.toml、YAML front matter、Mustache テンプレート、静的ファイル、タグページ、Markdown 部品の設定と検証を扱う。
---

# vss のサイト制作

vss は Markdown を HTML に変換する静的サイトジェネレーターです。
既存サイトを編集するときは、まず `vss.toml` と `layouts/`、対象の Markdown を読み、既存の構成に合わせてください。
インストール済みバイナリの引数は `vss --help` と各サブコマンドの `--help` で確認できます。

## サイトの作成と検証

```sh
vss new my-site
cd my-site
vss build
vss serve
```

- `vss new <DIR>` は、未作成または既存のディレクトリに雛形を生成します。
  `.git/` や隠しファイルなど、雛形と無関係な既存ファイルは保持し、必要な既存ディレクトリは再利用します。
  雛形の配置先に衝突があれば、生成開始前にエラーにし、既存ファイルは上書きしません。
  生成先までのパスや雛形の配置に使うパスにあるシンボリックリンクは拒否しますが、無関係なリンクは変更しません。
  カレントディレクトリには `vss new .` を使えます。
  サイトルートの `.gitignore` は生成も変更もしません。
- `vss build` と `vss serve` は、サイトルートをカレントディレクトリとして実行します。
  設定ファイルの既定値は `vss.toml` で、`--config ./custom.toml` で変更できます。
  `--config` はサイトルートを変更しません。
- `vss build` は出力先を削除して再生成します。
  出力ディレクトリには手書きのファイルや保存が必要なデータを置かないでください。
  `build` と `serve` は、設定の `dist` で指定した出力先の直下に、`*` と末尾改行を内容とする `.gitignore` を生成します。
  出力先を再生成するたびに同じ内容で作り直し、`.gitignore` 自身を含む生成物を Git の追跡対象から除外します。
  タグページの出力先がこの `.gitignore` と重なる設定はエラーになります。
  すでに Git で追跡されている生成物の追跡は解除しません。
- `vss serve` は初回ビルド後、変更を検知して再ビルドします。
  既定の URL は `http://localhost:8080` で、`--port 3000` のように変更できます。
  再ビルドが成功すると、開いているページがブラウザーで自動的に再読み込みされます。
  ライブリロード用のスクリプトは出力ディレクトリに書き込まれません。
- 編集後はサイトルートで `vss build` を実行し、生成された HTML と静的ファイルを確認してください。
  公開するのは出力ディレクトリの中身です。

## vss.toml

```toml
site_title = "My site"
site_description = "Site description"
base_url = "https://example.com"
dist = "dist"
static = "static"
layouts = "layouts"

[build]
ignore_files = ["README.md"]

[build.markdown]
allow_dangerous_html = false
heading_anchors = false

[build.tags]
enable = true
template = "tags/default.html"
url_pattern = "/tags/{tag}/"
```

`dist`、`static`、`layouts` はサイト内の相対ディレクトリを指定します。
サイトルートそのもの、絶対パス、`..`、入力と出力が重なる指定は使用できません。
`dist` はシンボリックリンクを経由できず、`partials/` や `.git/`、設定ファイルとも重ねられません。
公開前に `base_url` を HTTP(S) の公開先 URL に設定してください。

既定では Markdown はサイトルートから再帰的に探索され、`posts/hello.md` は `dist/posts/hello.html` になります。
`build.ignore_files` はパスに含まれる文字列で除外します。glob パターンではありません。
`.` 始まりのディレクトリ内の Markdown は探索しませんが、`.draft.md` のようなファイル名だけでは除外されません。
公開したくない Markdown は `draft: true` を指定するか、サイト外、隠しディレクトリ、除外設定を使ってください。
下書き指定は静的ファイルのコピーには適用しないため、非公開の原稿や添付ファイルを `static/` に置かないでください。
入力のシンボリックリンクはビルド対象外です。

`static/` の中身は出力先へコピーされます。
CSS、画像、JavaScript などを配置してください。
隠しパスはコピーされませんが、静的ルート直下の `.well-known/` は例外です。
その配下の隠しパスは引き続き除外されます。

## Markdown と YAML front matter

```markdown
---
title: 記事のタイトル
description: 記事の説明
author: Author
pub_datetime: "2026-10-28T09:00:00+09:00"
post_slug: hello
is_post: true
draft: false
og_image: /images/cover.png
tags:
  - news
---

# 記事の本文
```

front matter は省略できます。
キーは `snake_case` を使います。
`draft` と `is_post` には引用符のない真偽値を指定します。
`draft` は省略時に `false` です。
`is_post` の既定値は `build.posts.directory` の設定に従い、未設定なら `false` です。
文字列、数値、`null` はビルドエラーです。
`draft: true` は個別ページ、記事一覧、タグ一覧、タグページの投稿から除外し、Markdown 部品にも適用します。
`serve` 中に公開から下書きに変えると以前の生成物と一覧を更新します。
下書きのプレビューオプションはありません。
出力パスは Markdown のファイルパスで決まり、`post_slug` は出力先を変更しません。
`og_image` は HTTP(S) の絶対 URL またはサイト内のパスを指定し、テンプレートでは解決済みの `og_image_url` を使います。
front matter は 64 KiB、タグは 1 ファイル 128 個、1 個 256 UTF-8 バイトまでです。
パストラバーサルや Windows で無効なファイル名になるタグは、タグリンクとタグページから除外されます。

## Mustache テンプレート

`layouts/default.html` を基本テンプレートとして用意します。
本文の HTML は `{{{contents}}}` で差し込みます。
二重波括弧は HTML をエスケープするため、通常のテキスト値に使います。

```html
<title>{{title}} | {{site_title}}</title>
{{#og_image_url}}<meta property="og:image" content="{{og_image_url}}">{{/og_image_url}}
<main>{{{contents}}}</main>
{{#has_tags}}
<nav>{{#tags}}<a href="{{url}}">{{name}}</a> {{/tags}}</nav>
{{/has_tags}}
```

ページでは `site_title`、`site_description`、`base_url` と front matter の各値を参照できます。
`tags` は `name` と `url` を持つリスト、`has_tags` は表示可能なタグの有無です。
タグページのテンプレートは既定で `layouts/tags/default.html` です。
タグページでは `tag_name` と `posts` を参照し、各投稿の `title`、`description`、`author`、`pub_datetime`、`url`、`tags` を使えます。

### ページ自身の URL

通常ページとタグページのテンプレートでは、`page_url` と `canonical_url` を参照できます。
`page_url` はサイトルートを基準とするパーセントエンコード済みのパスです。
通常ページは `/index.html` のように出力ファイル名を含み、タグページは `build.tags.url_pattern` に従います（既定では `/tags/news/` の形式）。
記事一覧の `{{#posts}}` 内の `url` は、引き続き一覧の各記事を指します。

`canonical_url` は `base_url` のパスを保持した絶対 URL です。
たとえば `base_url = "https://example.com/blog"` なら、トップページは `https://example.com/blog/index.html` になります。
`base_url` には認証情報、クエリ、フラグメントを含まない HTTP(S) の絶対 URL を指定します。
`base_url` が未設定か、この条件を満たさない場合は `canonical_url` が空になります。

正規 URL を出力するには、通常ページとタグページのレイアウトの `<head>` に同じコードを追加します。
vss は canonical タグを自動で挿入しません。`/404.html` でも `canonical_url` は使えます。共通レイアウトでこのページだけタグを省くには、次のコードを `{{^is_404}}` と `{{/is_404}}` で囲みます。

```html
{{#canonical_url}}
<link rel="canonical" href="{{canonical_url}}">
{{/canonical_url}}
```

### 見出し ID と目次

`[build.markdown]` の `heading_anchors = true` で、通常ページの Markdown 見出しに ID を付けます。
既定は `false` で、従来の HTML 出力は変わりません。
`## 生活` が 2 件あるページでは `#生活` と `#生活-1` で各見出しに移動できます。
生 HTML の見出し、コードブロック、Markdown 部品は対象外です。
生 HTML の許可設定は独立しています。

目次を表示するレイアウトでは、`has_headings` と `headings` を使います。
各項目には `level`（1–6）、`text`（装飾を除いた表示名）、`id`（出力した見出し ID）が含まれます。

```html
{{#has_headings}}
<nav aria-label="目次">
  <ol>{{#headings}}<li><a href="#{{id}}">{{text}}</a></li>{{/headings}}</ol>
</nav>
{{/has_headings}}
```

### 記事一覧とタグ一覧

通常ページでは `posts` と `all_tags` を参照できます。
`posts` は `is_post: true` の公開ページで、タグなし記事も含みます。
記事ディレクトリ内の固定ページには `is_post: false` を指定してください。
各記事の値は `title`、`description`、`author`、`pub_datetime`、`url`、`tags`（タグ名の文字列リスト）です。
`url` はサイトルートからのパーセントエンコード済みパスです。
`pub_datetime` の降順で、RFC 3339 の日時と `YYYY-MM-DD`（UTC 午前 0 時）を比較します。
日付欠落や不正な形式は末尾、同日時は URL 昇順です。
`build.posts.directory = "posts"` を指定すると、`posts/index.md` を除く配下の原稿が既定で記事になります。
この設定では記事の `pub_datetime` が空のときに `date` を使います。
`build.posts.author` は既定の著者、`build.posts.recent` は `recent_posts` の件数です。

`all_tags` は一覧対象の記事だけを集計した `name`、`url`、`count` のリストで、タグ名昇順です。
同一記事の重複タグは 1 件と数え、安全でないタグ名は除外します。
既存のタグページは互換性のため `is_post` に関係なくタグ付き公開ページを対象とし、その `posts` は通常ページとは対象が異なります。
`build.tags.enable = false` でも一覧データは渡しますが、リンク先は自動生成しません。

一覧は通常の Markdown ページと対応するテンプレートで作ります。
たとえば `posts/index.md` と `layouts/posts/index.html` を用意します。
新しい一覧用の出力先を自動生成する機能ではありません。

```html
<ul>{{#posts}}<li><a href="{{url}}">{{title}}</a> {{pub_datetime}}</li>{{/posts}}</ul>
{{^posts}}<p>公開記事はありません。</p>{{/posts}}
<ul>{{#all_tags}}<li><a href="{{url}}">{{name}}</a>（{{count}} 件）</li>{{/all_tags}}</ul>
```

一覧データの変更時はすべての通常ページを再描画します。
タグの URL パターンが一覧ページの出力先と重ならないようにしてください。

再利用する Markdown はサイトルートの `partials/` に置きます。
`partials/news.md` の変換済み HTML は `{{{partials.news}}}` で参照できます。
部品は単独のページやタグページの投稿にならず、front matter の値も公開しません。
ramhorns の `{{>file}}` による HTML テンプレートの include は未対応です。

`allow_dangerous_html` は既定の `false` を維持してください。
信頼できない Markdown に対して有効化しないでください。

## 既存サイトからの移行

- `build.content_roots = ["src/content", "pages"]` で原稿の探索範囲を限定します。各ディレクトリからの相対パスが出力先の基準です。
- `static = { directory = "public", exclude = ["models"] }` で静的ファイルのコピー対象から `public/models/` を外します。
- `build.pretty_urls = true` は `posts/hello.md` を `posts/hello/index.html` に出力します。`index.md` とルートの `404.md` はそのまま拡張子が変わります。
- `build.shell = "shell.html"` を使う場合、共通 HTML の `{{{body}}}` に各レイアウトが入ります。`page_url` と `canonical_url` は通常ページとタグページの両方で使えます。
- 既定の Markdown 変換を維持するには `build.markdown.heading_ids = true` でレベル 2〜6 の見出しに ID を補います。`heading_anchors = true` を併用した場合はそちらが優先されます。`reserved_ids` でレイアウトの ID を予約できます。
- `build.markdown.toc_min_headings = 3` で見出し ID を付け、レベル 2 の見出しが 3 個以上ある場合に `has_toc` と `toc` の各要素の `id`、`text` を使えます。全見出しの一覧 `headings` は件数にかかわらず利用できます。
- `build.feed.enable`、`build.feed.by_tag`、`build.sitemap` は個別に設定します。フィードには公開記事の日付と `build.posts.author` が必要です。フィードとサイトマップにも `base_url` の公開先パスが反映されます。認証情報、クエリ、フラグメントを含まない HTTP(S) の絶対 URL を指定します。
- `build.images.enable = true` でサイトルートから参照する JPEG と PNG のプレビューを生成します。

移行前の出力をサイト外に保存し、ビルド成功後に URL、内部リンク、画像、記事一覧、フィード、サイトマップを比較します。
`vss serve` で記事を下書きに戻したときに、公開ページと一覧の項目が消えることも確認します。

## この SKILL の配置

```sh
vss skill install --dir ./path/to/skills
```

指定した親ディレクトリの `vss/SKILL.md` に、バイナリ同梱の SKILL を配置します。
親ディレクトリは必要に応じて作成します。
既存の `vss/` があると通常はエラーになります。
同梱版に更新するには `--force` を指定してください。上書きするのは `vss/SKILL.md` だけです。
`vss` や `vss/SKILL.md` がシンボリックリンクの場合はエラーになります。
このコマンドだけはサイト外でも実行でき、`vss.toml` は不要です。
Agent 固有の保存先の選択、設定ファイルの変更、外部 SKILL のダウンロードは行いません。
