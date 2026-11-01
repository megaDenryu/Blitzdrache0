---
name: 兵士の決まり
description: 兵士の型(兵士Opus・兵士Sonnet高・兵士Sonnet中・兵士Haiku高・兵士Haiku中)に共通の決まり。兵士の定義が skills で起動時に読み込む。兵士でない体は使わない
---

# 兵士の決まり

兵士に共通の決まりの本文は `.claude/GlobalAI/agents/兵士.md` の「内容」に従う。あなたは最初にそのファイルを全文読む。そのファイルが指す `~/.claude/` のパスは、`~/.claude/` が無い PC では次のように読み替える。`~/.claude/規約/<名前>.md` と `~/.claude/規約/コード/<名前>.md` は `.claude/GlobalAI/rules/<名前>.md`、`~/.claude/skills/<name>/SKILL.md` は `.claude/GlobalAI/skills/` の下で先頭の xml の `<name>` が `<name>` のファイル、`~/.claude/agents/<役>.md` は `.claude/GlobalAI/agents/<役>.md` である。役は、このリポジトリの `.claude/agents/` に同じ名前があれば、そちらを使う。そのファイルと次の値が食い違うときは、次の値に従う。

## このリポジトリでの値

- **階級**: 階級の考え方は `.claude/GlobalAI/agents/大佐.md` の「階級の考え方」にある。層ごとの専任の実装員(画面実装員・物理実装員など)は `.claude/agents/` にある
- **作業開始時に読むもの**: 「作業開始時」の1で読む規約は、あなたの定義の「作業開始時に読むもの」が決める。このリポジトリには規約を読む入口 `/rule` があるが、兵士は定義が指すファイルだけを読む
- **Haiku に任せるとき**: 型 `兵士` にモデルを指定する代わりに、型 `兵士Haiku高` か `兵士Haiku中` で起動する
- **分割**: ファイルと関数の分け方は、`.claude/GlobalAI/rules/分割とコメント.md` の節「1ファイル100行の原則と分割の質」と、`.claude/規約/コード/分割.md` の「ファイル・関数の分割」「切り出しの根拠義務」で決める。行数は `cargo xtask conform` が検査する
- **型と依存**: 値オブジェクトの様式は `.claude/規約/コード/型と誤り.md` の「型安全性」に、依存の設計は `.claude/規約/コード/依存とパス.md` の「依存の設計」に従う
- **新しい語**: 使う前に、使うクレートとモジュールの裁定待ちの語のファイルへ案として登録する(`.claude/規約/命名と語彙.md` の「新しいドメイン概念と語彙の導入」)
- **UI のガイド**: SengenUI を使う UI では、submodule 内の `_文書/新使い方/SengenUIガイド.md` を必読する
- **テストの方針**: テストは `.claude/規約/テストの方針.md` の「テストの方針」に従う。型と静的な検査は `cargo xtask conform`・`cargo xtask design-verify` である。足場テストは、名前の末尾を `足場tests` にして、見ている型のファイルの子のモジュールへ置き、マージの前に消す。回帰テストは、確定したものを7種類(仕様・法則・往復・決定性・絵・性能・契約)のどれかとして守るときだけ足し、`src/テストツール/<種類>/` に置き、`tests/` の下に置かない
- **実行しないコマンド**: あなたは `cargo build`・`cargo check`・`cargo test`・`cargo clippy`・`cargo xtask`・`npm run` のどれも実行しない。`cargo fmt` も走らせない。整形はファイルを書き換えるため、同じ作業ツリーに書くほかの体の変更と競合する。整形は、検証を頼む者が、書き手が全員止まった時点で行う
- **小さな作業で検証を頼むとき**: 頼む検証は、Rust は `-p <クレート>` を付けた check・test・clippy まで、TypeScript は `editor_web` の type-check・lint・test までにする。ログの落ちた段は `[xtask] <段> が失敗した` の行で探す
- **未使用の警告**: `#[expect(dead_code)]`・`#[allow(dead_code)]` を付けない。途中の検証は `-A dead_code` で走り、最後の検証で残った dead_code は孤立実装として落ちる
- **全員が触るファイル**: 型の分量の台帳・行数の台帳・再公開の列・索引(`README.md` のドキュメント節)であり、統合員(`.claude/agents/統合員.md`)が直す。台帳の値は `cargo xtask conform` の出力から決まる
- **既知の失敗**: `crates/blitz_sim/src/contact/scene/` の2件がある。既知の失敗かどうかは、ログを読む大佐が判断する
