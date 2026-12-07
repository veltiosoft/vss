# Markdown の見出しに ID を付け、目次を生成できるようにする

- Created: 2026-12-07
- Completed: 2026-12-07
- Branch: `feature/add-heading-anchors-and-toc`
- Polished: YYYY-MM-DD
- 状態: 解決済み
- ラベル: `enhancement`, `migration`
- 元 issue: なし（ローカル起票）

## 目的

長い記事の節へ目次から移動できるようにし、特定の節を `#生活` などの URL で共有できるようにする。
vss へ移行したサイトで、見出し ID と目次を付けるためだけに生成済み HTML を後処理しなくて済むようにしたい。

## 対応前の状況

`src/subcommand_build.rs` の `markdown_to_html` は Markdown を GFM として変換するが、見出し ID は生成しない。
通常ページの `RenderContext` には本文の HTML が渡るが、見出し一覧は渡らない。
`vss 2026.11.2` で `## 生活` を複数含む原稿をビルドすると、ID のない `<h2>生活</h2>` が出力された。
`v2026.11.3` の該当実装に差分はない。

`tsurutatakumi.info` の文字絵版では、ビルド後に GitHub と互換性のある方式で見出しに ID を付け、h2 が 3 件以上の記事に折りたたみの目次を加えている。

## 設計方針

- 見出し ID の自動生成は opt-in とし、目次の表示はテンプレート側で選べるようにする。目次を表示しなくても、見出し ID は節への直リンクに使える。
- 見出しレベル、表示名、実際に出力した ID をテンプレートへ渡す。目次の見た目や表示条件は固定しない。
- 日本語、インライン装飾、同名の見出しに対する ID の規則を決める。既存サイトのフラグメントを維持できるよう、GitHub 互換の方式を候補とする。
- 生 HTML の許可設定を変更せず、実際の Markdown 見出しだけを対象にする。

## 完了条件

- [x] 機能を有効にすると、日本語、インライン装飾、重複する見出しを含む原稿から、一意で再現可能な ID と見出し一覧が生成される。同じ ID に目次と外部からのフラグメントリンクが到達する。
- [x] コードフェンス内の `##` は目次に含まれず、機能を有効にしない場合は既存の HTML 出力が変わらない。
- [x] `vss build` と `vss serve` で、同じ原稿から同じ見出し ID と目次が生成される。設定とテンプレートでの利用例を文書化する。

## 解決方法

- [PR #76](https://github.com/veltiosoft/vss/pull/76) で `build.markdown.heading_anchors` を追加した。既定値は `false` とし、無効時は従来の HTML 出力を維持する。
- 有効時は通常ページの Markdown 見出しに ID を付け、`headings`（見出しレベル、表示名、ID）と `has_headings` をテンプレートへ渡す。目次の表示はテンプレートで選べる。
- 日本語を保持し、装飾を除いた見出しのテキストから ID を作る。見出し同士、または脚注や脚注参照の ID と重複するときは、見出し側に連番を付ける。
- `src/subcommand_build/tests/headings.rs` で、同名見出し、コードフェンス、生 HTML の許可設定、脚注との衝突、増分ビルドを検証した。Chrome では `vss build` と `vss serve` の両方で、日本語フラグメントと目次からの移動、脚注への移動と戻りリンクを確認した。
- [README の利用例](https://github.com/veltiosoft/vss/blob/main/README.md#heading-anchors-and-table-of-contents) に、設定とテンプレートの例を記載した。有効化すると既存の外部リンクが参照する脚注 ID が変わる場合があることも明記した。
