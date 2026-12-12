# repo-tools のリポジトリ固有の事情

このファイルは、Blitzdrache0 でスキル `repo-tools` を使うときと、hook「道具の置き場の知らせ」が知らせるときの、このリポジトリの道具の置き場と索引である。置き場の決まりの正本は、規約 `.claude/規約/ツールとドキュメントの配置.md` にある。

## 置き場と索引

- 置き場: `scripts/`(Python と bash の道具)。製品のクレートを使う道具と、コード健康診断の列に組み込む道具は `cargo xtask` のサブコマンド(引数なしの `cargo xtask` で一覧を出す)
- 索引: `README.md` の節「scripts の道具」(`scripts/` の道具の一覧)。`cargo xtask` の一覧は、引数なしの `cargo xtask` が出す
