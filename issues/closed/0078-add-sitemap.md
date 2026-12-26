# 公開 URL からサイトマップを生成する

- Created: 2026-12-26
- Completed: 2026-12-26
- Branch: feature/add-sitemap
- Polished: {YYYY-MM-DD}
- 状態: 解決済み
- 優先度: P2
- ラベル: `enhancement`, `migration`
- 元 issue: なし（ローカル起票）

## 目的

公開ページを検索エンジンに知らせる sitemap.xml をビルド時に生成する。

## 現状

`src/subcommand_build.rs` は通常ページとタグページを別々に出力する。移行元は出力後に HTML を列挙してサイトマップを生成している。

## 完了条件

- [x] 通常ページとタグページを絶対 URL で列挙し、404 と下書きを除く。
- [x] XML のエスケープ、出力衝突、serve での更新を検証する。

## 解決方法

- `build.sitemap = true` で公開ページとタグページの正規 URL をソートし、`sitemap.xml` を作る。下書きとルートの 404 ページは除外する。
- XML の解析、出力衝突、下書きへの変更をテストした。実サイトの 99 件の URL が移行前と一致した。
