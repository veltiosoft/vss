# CHANGELOG

- CHANGE
  - 後方互換性のない変更
- UPDATE
  - 後方互換性がある変更
- ADD
  - 後方互換性がある追加
- FIX
  - バグ修正

## main

## v2026.12.1

- [ADD] `build.content_roots` で Markdown の探索範囲を限定し、`static.exclude` で静的ファイルのコピー対象から指定パスを除外できるようにする
- [ADD] `build.pretty_urls` でディレクトリ形式の URL を生成し、`build.protect_dist` で既存の出力先を保護できるようにする
- [ADD] 通常ページとタグページで共通の HTML を使う `build.shell`、ルートの 404 ページを識別する `is_404`、記事の既定値、新着記事一覧を追加する
- [ADD] `build.markdown.reserved_ids` でレイアウト用の ID を予約し、`toc_min_headings` でレベル 2 の見出し数に応じた目次を表示できるようにする
  - `heading_anchors` と `headings` は従来どおり使える。既定の Markdown 変換を維持してレベル 2〜6 に ID を補う場合は `heading_ids` を使う。
- [ADD] ナビゲーションの現在位置、表の見出しと長い文字列の折り返しを設定できるようにする
- [ADD] 公開記事の Atom フィード、タグ別フィード、サイトマップを生成できるようにする
- [ADD] ローカルの JPEG と PNG からプレビューを生成し、元画像へのリンクと表示寸法を付けられるようにする
- [UPDATE] `vss serve` でディレクトリ形式の URL と `404.html` の配信に対応する
- [FIX] Windows で `build.ignore_files` に `/` 区切りのパスを指定したときも除外し、ファイル作成後の親ディレクトリの更新通知による二重ビルドを防ぐ

### misc

- [UPDATE] サイト移行時の検証手順をクックブックと同梱スキルに追加する
- [UPDATE] HTML 処理に使う MPL-2.0 の依存クレートのソース入手先を配布物に記載する

## v2026.12.0

- [ADD] 通常ページとタグページのテンプレートに `page_url` と `canonical_url` を追加する
  - `base_url` に基づく正規 URL をテンプレートで出力できる。canonical タグの自動挿入や、既存の出力パスとリンクの変更は行わない。
- [ADD] `build.markdown.heading_anchors` で Markdown の見出しに ID を付け、通常ページのテンプレートに目次用の見出し一覧を渡す
  - 既定では従来の HTML 出力を維持する。有効化すると、目次を表示しないページでも `#生活` のようなフラグメントで見出しにリンクできる。
  - 有効化したページでは、既存の脚注への外部リンクに使っていた ID が変わる場合がある。
- [UPDATE] `self_update` と間接依存をセキュリティ修正版に更新する
  - `self_update` を `1.3.4` に更新し、署名機能の間接依存 `curve25519-dalek` を `5.1.0` に更新する。
  - `serde_json` を `1.0.157` に更新する。

## v2026.11.3

- [UPDATE] `futures-util`、`hyper`、`ramhorns` を更新し、メンテナンスが終了した `pin-utils` と `proc-macro-error` への依存を解消する
  - GitHub Releases のリリースノートと配布アーカイブに、MPL-2.0 の `ramhorns` 系クレートのソース入手先を記載する。

## v2026.11.2

- [ADD] `vss skill install --force` で既存の `vss/SKILL.md` を同梱版に置き換えられるようにする
  - `--force` を指定しない場合は引き続き上書きしない。他のファイルは変更せず、配置先のシンボリックリンクは拒否する。
- [FIX] 依存関係 `cookie` を `0.18.3` に更新し、[RUSTSEC-2026-0594](https://rustsec.org/advisories/RUSTSEC-2026-0594) に対応する

## v2026.11.1

- [UPDATE] `vss --help` と各サブコマンドのヘルプを現行の CLI に合わせて更新する
  - `build` と `serve` の任意オプションの既定値、ライブリロード、入れ子のコマンドの完全な呼び出し方を案内する。
- [FIX] `vss self` と配下のコマンドで、`--help` または `-h` が指定されたときに処理を実行せずヘルプを表示する
  - `--version` が同時に指定された場合もヘルプを優先する。
- [FIX] 依存関係 `url` を `2.5.9` に更新する
  - `Url::origin()` のスタックオーバーフローに関する [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592) に対応する。

### misc

- [CHANGE] リポジトリから旧 Go 版の `go/` ディレクトリを削除する
  - 現行のソースからは Rust 版を利用する。旧 Go 版のソースは削除前の Git 履歴で参照できる。
- [UPDATE] GitHub Pages のデプロイに使う Action を Node.js 24 対応版に更新する

## v2026.11.0

- [ADD] front matter の `draft: true` による下書きの公開除外を追加する
  - 個別ページ、記事一覧、タグ一覧、タグページの投稿から除外し、Markdown 部品にも適用する。下書きプレビューは提供しない。
  - `serve` 中に公開から下書きへ変更した場合は、以前の生成ページと不要になったタグページを削除し、一覧を更新する。
  - 静的ファイルのコピーは対象外のため、非公開の原稿や添付ファイルは `static/` に置かない。
- [ADD] 通常ページのテンプレートに記事一覧 `posts` とタグ一覧 `all_tags` を追加する
  - `is_post: true` の公開ページを記事一覧に含め、タグなし記事にも対応する。`all_tags` は対象記事のタグ名、URL、記事件数を提供する。
  - 一覧は通常の Markdown ページと対応するテンプレートで作成する。記事のメタデータ変更時は通常ページの一覧を再描画する。
  - `draft` と `is_post` は省略時に `false` とし、文字列、数値、`null` などの真偽値以外はビルドエラーにする。
- [ADD] `vss serve` で再ビルドに成功するとブラウザーを自動で再読み込みする
  - 通知とクライアントスクリプトは開発サーバー専用で、ビルド成果物には含めない。
  - 正常終了時に接続中のブラウザーへ終了を通知し、自動再接続を止める。再起動後はプレビューページを手動で再読み込みする。
- [UPDATE] 記事一覧とタグページの投稿を `pub_datetime` の降順、同日時は URL 昇順に並べる
  - RFC 3339 の日時と `YYYY-MM-DD` を比較し、日付のみは UTC 午前 0 時として扱う。日付欠落や不正な形式は末尾に置く。
  - 記事リンクのパス要素をパーセントエンコードし、出力ファイル名は変更しない。
- [UPDATE] 公式サイトを導入から公開までを案内する 1 ページに刷新する
  - スマートフォンと PC に対応する。配色は初期状態ではシステムに追従し、太陽と三日月のアイコンボタンでライトモードとダークモードを切り替えられる。
  - vss で作られたサイトとして Pistachio Studio と quojama.com を紹介する。
  - 新サイトの公開先は `https://veltiosoft.github.io/vss/` とし、旧 Cloudflare Pages は変更しない。
- [UPDATE] 公式サイトに目的別のクックブックを追加する
  - SNS 共有用の OGP 画像と説明の設定例を掲載する。
- [UPDATE] クックブックに Markdown 部品（`partials`）の設定例を追加する
  - 共通フッターと、お知らせがあるときだけ表示するバナーの作り方を掲載する。
- [FIX] 公式サイトでファビコンの取得が 404 になる問題を修正する
- [FIX] OGP 画像の回帰テストが削除済みのテンプレートを参照してコンパイルできない問題を修正する
- [FIX] 依存関係 `quinn-udp` と `rustix` を RustSec の指摘に対応したバージョンへ更新する
  - `quinn-udp` を `0.5.16`（[RUSTSEC-2026-0538](https://rustsec.org/advisories/RUSTSEC-2026-0538.html)）、`rustix` を `1.1.6`（[RUSTSEC-2026-0486](https://rustsec.org/advisories/RUSTSEC-2026-0486.html)）に更新する。

## v2026.10.1

- [CHANGE] 雛形の `.gitignore` をサイトルートへの生成からビルド出力先への生成に変更する
  - `vss new` はサイトルートの `.gitignore` を生成も変更もしない。
  - `vss build` と `vss serve` は、設定の `dist` で指定した出力先の直下に `*` と末尾改行を内容とする `.gitignore` を生成し、出力先の再生成時も同じ内容で作り直す。
  - タグページの出力先が生成する `.gitignore` と重なる場合はエラーにし、除外ルールの上書きを防ぐ。
  - すでに Git で追跡されている生成物は追跡されたままとなるため、必要に応じて `git rm -r --cached -- dist/` などで追跡を外す。
- [ADD] AI Agent 向けの同梱 SKILL を配置する `vss skill install --dir <DIR>` を追加する
  - 指定した親ディレクトリの `vss/SKILL.md` に配置し、未作成の親ディレクトリは作成する。既存の `vss` は上書きせずエラーにする。
  - サイト外でも `vss.toml` なしで実行でき、成功時は配置先の絶対パスを表示する。
- [UPDATE] `vss new` で雛形と衝突しない既存ディレクトリへの生成を許可する
  - `.git/` や隠しファイルなど無関係な既存ファイルを保持し、必要な既存ディレクトリは再利用する。
  - 雛形の配置先の衝突は生成開始前に検査し、既存ファイルの上書きや配置先のシンボリックリンクの追跡は行わない。

## v2026.10.0

- [CHANGE] バージョンを Calendar Versioning (CalVer) の `YYYY.M.MICRO` 形式に移行する
  - 年を西暦 4 桁で、月を 1 から 12 の非ゼロ埋めで、月内のリリース回数をマイクロで表す。
  - 最初の CalVer は `2026.10.0` で、2026 年 10 月の最初のリリースを表す。リリースタグは `v2026.10.0` のように付ける。
  - 仕様は [CalVer](https://calver.org/) に従い、セグメントをゼロ埋めしないため、バージョン文字列は SemVer としても解釈できる。
  - これにより `Cargo.toml` のバージョン書式と `vss self update` のバージョン比較はそのまま動作する。
  - リリースワークフローのタグ検証は月を 1 から 12 に限定して CalVer を強制する。旧形式 `0.x` 系のタグは今後作らない。
  - 特定バージョンをインストールするときは `v2026.10.0` のように新しいタグ形式を渡す。README とドキュメントサイトの使用例に Versioning を追記した。

## v0.22.0

- [CHANGE] `dist` をサイト内の専用ディレクトリを指す相対パスに限定する
  - サイト外・サイトルート・入力ディレクトリ・Git ディレクトリと重なるパスや、シンボリックリンクを経由するパスは、`build` と `serve` の削除・書き込み前に拒否する。
  - 絶対パスや `..` を含む設定は、`dist = "public"` などのサイト内のパスへ変更する。
- [CHANGE] `static` と `layouts` をサイト内の相対パスに限定し、静的ファイルの隠しパスを公開対象から除外する
  - サイト外・サイトルート・出力先と重なる入力は、`build` と `serve` の出力削除前に拒否する。サイト外入力を使う設定はサイト内へ移す。
  - 静的ファイルはルート直下の `.well-known/` のみ隠しパスの例外とし、その配下を含め `.env`、`.git/`、`.ssh/` などは全体・増分ビルドともコピーしない。
  - 入力ルートに指定された機密ディレクトリは、Windows の末尾ドット・空白や実体が同じ別名も拒否する。
- [CHANGE] インストーラーは SHA-256 チェックサムを検証してから必要なバイナリだけを配置する
  - ダウンロードとリダイレクトを HTTPS に限定し、検証失敗時は既存バイナリを保持する。チェックサムのない旧リリースはこのインストーラーではインストールできない。
  - PowerShell 版の配布元と ZIP 内の実行ファイルのパスを現行リリースに合わせる。
- [CHANGE] Windows で無効なタグ名をすべての OS でタグリンク・タグページの公開対象から除外する
  - 無効文字、末尾のドット・空白、予約デバイス名を含むタグはビルドを失敗させず無視する。名前の置換は行わず、英数字・日本語・`C++`・`a b` などの既存の URL と出力先を維持する。
- [UPDATE] 自己更新とサーバーの依存を既知の脆弱性の修正版へ更新し、CI に `cargo audit` を追加する
  - `self_update` を更新し、`ureq` と `rustls`、`webpki-roots` による TLS 検証を使用する。
  - frontmatter の YAML パーサを `serde-saphyr` に移行し、未メンテナンスの `serde_yaml` / `unsafe-libyaml` への依存を除く。
- [FIX] Windows でも入れ子のテンプレートを読み込み、増分更新できるよう、テンプレートキーのパス区切りを統一する
- [FIX] Windows の増分ビルドで、拡張長プレフィックス付きのサイト内パスをサイト外と誤判定しないようにする
  - 既存の祖先の実体を照合して Windows の短縮名も扱い、削除済み入力の処理とサイト外パスの拒否を維持する。
- [FIX] リリース時のタグ名を環境変数経由で渡し、シェルへのコマンド注入を防ぐ
  - リリースタグの書式を検証し、ジョブの権限を限定し、使用アクションを commit SHA に固定する。
  - 配布アーカイブの SHA-256 チェックサムと GitHub Artifact Attestations を生成する。
- [FIX] `serve` で許可外・欠落・重複した Host ヘッダを拒否し、セキュリティヘッダを付与する
  - `localhost` と `127.0.0.1` のみを許可し、ルート直下の `.well-known/` を除く隠しパスは配信しない。既定のバインド先は `127.0.0.1` のままとする。
- [FIX] `new` で生成先の祖先にシンボリックリンクがある場合も拒否する
  - ディレクトリハンドルと nofollow の相対操作で雛形を作成し、検査後のリンク置換による書き込み先の逸脱を防ぐ。
- [FIX] `self update` の未対応 OS・アーキテクチャで panic せず、対応状況を示すエラーを返す
- [FIX] Rust 版の `new` コマンドでビルド可能なサイトの雛形を生成する
  - 存在しないディレクトリと空の既存ディレクトリに対応し、`vss new .` でも生成できるようにする。
  - 空でないディレクトリへの生成は拒否し、既存ファイルを上書きしない。
  - 生成するテキストファイルの文字コードを UTF-8、改行を LF に統一する。
- [FIX] frontmatter の `og_image` をページテンプレートへ渡すようにする
  - URL を解決した `og_image_url` を追加し、HTTP(S) の絶対 URL とサイト内の画像パスに対応する。
  - 投稿テンプレートは画像未指定時に `og:image` を出力しない。

## v0.21.0

- [CHANGE] Markdown の自動探索で `.` 始まりのディレクトリを除外する
  - ページと Markdown 部品が対象。`.claude/` や `.github/`、入れ子のドットディレクトリ内の Markdown をページ化・部品化・タグ一覧への掲載対象にしない。
  - 静的ファイルとテンプレートは従来どおり読み込み、`static/.well-known/` もコピーする。サイト自体のディレクトリ名や Markdown ファイル名が `.` 始まりの場合は除外しない。
- [CHANGE] 入力のシンボリックリンクをビルド対象から除外する
  - Markdown、部品、テンプレート、静的ファイルと、それらのディレクトリへのリンクを辿らない。必要な入力は通常のファイルとして配置する。
- [CHANGE] タグのリンクをサイトルートからの URL に統一し、特殊文字をパーセントエンコードする
  - コロンと制御文字を含むタグは公開しない。タグの URL パターンにはサイト内のパスを指定する。
- [CHANGE] YAML frontmatter を 64 KiB、タグを 1 ファイル 128 個・1 個 256 バイトまでに制限する
  - 上限を超える入力や不正な frontmatter はビルドエラーにする。本文のサイズはこの制限の対象外とする。
- [FIX] 自己更新で使用する TLS 依存を更新し、信頼を取り消された証明書を拒否する
- [FIX] 入力のシンボリックリンクを経由したサイト外のファイルの公開を防ぐ
  - `serve` 中に入力がリンクへ置き換わった場合は全体を再ビルドし、以前の生成物も削除する。
- [FIX] タグ名から JavaScript URL が生成される問題を修正する
- [FIX] YAML の参照展開とタグのグループ化によるメモリ消費の増幅を防ぐ
  - frontmatter は必要な型へ直接読み込み、タグページでは投稿メタデータを複製せず共有する。

## v0.20.0

- [ADD] `serve` コマンドで初回ビルドおよび再ビルド時に処理時間を表示する
- [UPDATE] `serve` コマンドで変更内容に応じた増分ビルドを行うようにする
  - Markdown は変更されたページ、静的ファイルは変更されたファイル、テンプレートは利用するページを更新する。
  - 設定・Markdown 部品・ディレクトリ構成の変更や不要になったタグページがある場合は全体を再ビルドする。
  - 削除・リネーム後の生成物を更新し、設定変更後も新しい静的ファイル・テンプレート・配信先を使用する。
- [FIX] タグ名のパストラバーサルによる出力先の逸脱を防ぐ

## v0.19.1

- [FIX] Immutable Releases が有効な場合に配布バイナリを追加できない問題を修正
  - ドラフトリリースに全プラットフォームの成果物を追加し、すべてのビルドが成功した後で正式公開する

## v0.19.0

- [ADD] `partials/` の Markdown をテンプレートに差し込めるようにする
  - `{{{partials.news}}}` で HTML を参照し、`{{#partials.news}}…{{/partials.news}}` で空のときは欄ごと非表示にできる
  - 部品は通常ページ・タグページから参照でき、単独のページやタグ一覧の投稿としては出力しない
  - [#51](https://github.com/veltiosoft/vss/issues/51)

- [FIX] `serve` コマンドで `ls` 実行時にビルドが誤って走る問題を修正
  - `notify-debouncer-mini` から `notify-debouncer-full` に移行し、`EventKind::Access` を除外するようにした
  - [#46](https://github.com/veltiosoft/vss/pull/46)

## v0.18.0

- [ADD] tag ページ生成機能 (仮) を追加する
  - 実験的機能であるため、破壊的変更が行われる可能性があることに注意
  - @zztkm

## v0.17.0

- [ADD] 設定に `build.markdown.allow_dangerous_html` を追加する
  - この設定は vss が依存する markdown-rs の `allow_dangerous_html` を有効化するためのオプション
  - `allow_dangerous_html` に関するセキュリティリスクについては https://github.com/wooorm/markdown-rs/tree/1.0.0?tab=readme-ov-file#security を確認
  - @zztkm

### misc

- [UPDATE] `.github/workflows/update-docs.yaml` で利用する vss バイナリの取得は GitHub Release の latest から取得するように変更する
  - Go 実装のときにはビルド速度のおかげでドキュメント更新も時間がかからなかったが、Rust でのビルドには以前より時間がかかる
  - そのため、毎回ビルドするより latest から取得してくるようにした
  - @zztkm
- [UPDATE] `.github/workflows/update-docs.yaml` の runner 指定を ubuntu-latest から ubuntu-24.04 に変更する
  - @zztkm

## v0.16.0

- [UPDATE] 実装言語を Rust に移行する
  - 基本仕様の変更はない
  - @zztkm

## v0.14.0

- [UPDATE] 依存関係をアップデート
  - @zztkm

## v0.13.0

- [CHANGE] LICENSE を Apache License 2.0 に変更
  - @zztkm

## v0.12.0

- [UPDATE] ビルド設定に `build.goldmark.renderer` を追加しました
  - 現在サポートするオプションは `with_unsafe` のみ
  - `with_unsafe` は `true` または `false` を指定できる
  - `true` にすると、生の HTML せずにそのままレンダリングする
  - 詳しくは [goldmark のドキュメント](https://github.com/yuin/goldmark?tab=readme-ov-file#html-renderer-options) を参照

## v0.11.1

- [FIX] ignore_files の設定が機能していなかった問題を修正しました
  - @zztkm

### misc

- [CHANGE] organization を vssio から veltiosoft に変更しました
  - これに伴い、Go パッケージ `github.com/vssio/go-vss` は `github.com/veltiosoft/go-vss` に変更
  - @zztkm
- [UPDATE] パッケージ構成をフラットパッケージに変更しました
  - @zztkm
- [UPDATE] GitHub Actions に ci.yaml を追加しました
  - @zztkm

## v0.11.0

- [FIX] vss self update の最後に実行する `vss self version` が失敗する問題を修正しました

## v0.10.0

- [FIX] goroutine でコンテンツを生成するときに意図しないデータの上書きが発生し、ビルド結果が正しくないことがある問題を修正しました

## v0.9.0

- [UPDATE] コンテンツの生成を goroutine で行うようにしました
  - これにより、ビルド時間が短縮されることが期待されます

## v0.8.0

- [CHANGE] Yaml front matter のキーの命名規則を snake_case に変更しました
  - これに伴い、テンプレートのレンダリング時に使われる変数も変更されました
  - 今までは front matter が camelCase で vss.toml が snake_case でしたが、これはユーザーの認知負荷が高いと判断したので統一しました
- [CHANGE] vss.toml のキー名を変更しました
  - `title` を `site_title` に変更しました
  - `description` を `site_description` に変更しました
  - これに伴い、テンプレートのレンダリング時に使われる変数も変更されました
  - title と description は yaml front matter で使われているため、衝突を避けるために変更しました
- [UPDATE] Yaml front matter に `og_image` 変数を追加しました
  - og:image の設定に利用してください
- [UPDATE] Yaml front matter に `emoji` が設定されていて、かつ `og_image` が設定されていない場合、`og_image` 変数には emoji の画像パスが設定されるようになりました
  - og_image が設定されていない場合と判定される条件は以下の通りです
    - og_image が空文字列の場合
    - og_image が設定されていない場合

## v0.7.0

- [UPDATE] 設定に `build.goldmark.highlight` を追加しました
  - この設定を加えるとハイライト済みのコードブロックを生成するようになります
  - 使っているライブラリはこちら: <https://github.com/yuin/goldmark-highlighting>
  - 対応言語やスタイルについてはこちら: <https://github.com/alecthomas/chroma>
  - このバージョンでサポートしているキー
    - `style` (string)
    - `with_numbers` (bool)
- [FIX] vss serve 時に dist ディレクトリも監視対象に含んでしまい、無限ループに陥る問題を修正しました [#21](https://github.com/vssio/go-vss/issues/21)

## v0.6.0

空白の100年

- <https://github.com/vssio/go-vss/releases/tag/v0.6.0>

## v0.5.0

- [ADD] yaml front matter の読み取りをサポートしました (front matter は必須ではありません)
- [UPDATE] yaml front matter の追加に伴い、テンプレートのレンダリング時に使われる変数に変更が入りました
  - [UPDATE] front matter が設定されている場合、title と description は front matter の値が使われます
  - [ADD] 以下の変数が追加されました
    - author
    - pubDatetime
    - postSlug
    - tags
    - emoji
