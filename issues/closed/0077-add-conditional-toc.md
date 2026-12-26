# 見出しの予約 ID と件数に応じた目次を追加する

- Created: 2026-12-26
- Completed: 2026-12-26
- Branch: feature/add-conditional-toc
- Polished: {YYYY-MM-DD}
- 状態: 解決済み
- 優先度: P2
- ラベル: `enhancement`, `migration`
- 元 issue: なし（ローカル起票）

## 目的

Markdown 本文から生成した見出しと同じ ID を目次で参照する。

## 現状

[#70](0070-add-heading-anchors-and-toc.md) は見出しの一覧を提供する。移行元では共通レイアウトの ID を予約し、レベル 2 の見出しが一定数に達した記事だけに目次を表示している。

## 完了条件

- [x] 既定の出力を維持し、設定した場合に見出しへ一意な ID を付ける。
- [x] 見出し数に応じた目次をテンプレートで出力し、日本語、記号、重複、エスケープを検証する。

## 解決方法

- `build.markdown.heading_ids` でレベル 2 から 6 の見出しに ID を付ける。予約 ID と重複した場合は番号を付ける。
- `heading_anchors = true` では v2026.12.0 の見出し一覧を使う。本文と目次の ID の重複回避に `reserved_ids` を使える。
- `toc_min_headings` でレベル 2 の見出し数の下限を指定する。`has_toc` と `toc` を使い、目次の HTML はレイアウトで定義できる。
- 日本語、記号、重複、コード内の文字列をテストし、移行前後で目次 32 件のリンクが一致することを確認した。
