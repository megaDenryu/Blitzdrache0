# ME(blitz_esca の18件を仕様の回帰テストへ移す)の報告

私は、設計文書の節「ME」に従って、テスト6ファイル18件と準備6ファイルを `crates/blitz_esca/src/テストツール/仕様/` へ移した。私は、テストの本文・表明の式・関数名と、本体の型・関数の可視性を変えていない。

## 作った・変えた・消したファイル

### 作ったファイル

```text
crates/blitz_esca/src/テストツール.rs
crates/blitz_esca/src/テストツール/仕様.rs
crates/blitz_esca/src/テストツール/仕様/一つの区域test準備.rs
crates/blitz_esca/src/テストツール/仕様/区域の閉包に留まる歩行.rs
crates/blitz_esca/src/テストツール/仕様/単精度のビットの並びdef.rs
crates/blitz_esca/src/テストツール/仕様/地点と経路test準備.rs
crates/blitz_esca/src/テストツール/仕様/境目の許容幅の近くの歩行.rs
crates/blitz_esca/src/テストツール/仕様/旅の数え上げ.rs
crates/blitz_esca/src/テストツール/仕様/旅の数え上げの仕様.rs
crates/blitz_esca/src/テストツール/仕様/旅の数え上げtest準備.rs
crates/blitz_esca/src/テストツール/仕様/経路の開閉と旅行者の歩行.rs
crates/blitz_esca/src/テストツール/仕様/経路の開閉の出来事と予定.rs
crates/blitz_esca/src/テストツール/仕様/経路の開閉の数え上げ.rs
crates/blitz_esca/src/テストツール/仕様/経路の開閉の数え上げの仕様.rs
_codex/MEの報告.md
```

### 変えたファイル

```text
crates/blitz_esca/src/lib.rs
_doc/設計/Esca/設計正本.md
_doc/設計/設計オントロジー.md
_doc/設計/PR246の改名の対応表.md
_doc/検査報告/試験の仕分け_A1_2026-10-18.tsv
```

### 消したファイル

```text
crates/blitz_esca/src/tests.rs 消した
crates/blitz_esca/src/tests/一つの区域test準備.rs 消した
crates/blitz_esca/src/tests/区域の閉包に留まる歩行tests.rs 消した
crates/blitz_esca/src/tests/単精度のビットの並びdef.rs 消した
crates/blitz_esca/src/tests/地点と経路test準備.rs 消した
crates/blitz_esca/src/tests/境目の許容幅の近くの歩行tests.rs 消した
crates/blitz_esca/src/tests/旅の数え上げ.rs 消した
crates/blitz_esca/src/tests/旅の数え上げtests.rs 消した
crates/blitz_esca/src/tests/旅の数え上げtest準備.rs 消した
crates/blitz_esca/src/tests/経路の開閉と旅行者の歩行tests.rs 消した
crates/blitz_esca/src/tests/経路の開閉の出来事と予定tests.rs 消した
crates/blitz_esca/src/tests/経路の開閉の数え上げ.rs 消した
crates/blitz_esca/src/tests/経路の開閉の数え上げtests.rs 消した
```

## 移した先と元のファイル名の対応

元の置き場は `crates/blitz_esca/src/tests/`、移した先の置き場は `crates/blitz_esca/src/テストツール/仕様/` である。

| 移した先のファイル名 | 元のファイル名 |
|---|---|
| 一つの区域test準備.rs | 一つの区域test準備.rs |
| 区域の閉包に留まる歩行.rs | 区域の閉包に留まる歩行tests.rs |
| 単精度のビットの並びdef.rs | 単精度のビットの並びdef.rs |
| 地点と経路test準備.rs | 地点と経路test準備.rs |
| 境目の許容幅の近くの歩行.rs | 境目の許容幅の近くの歩行tests.rs |
| 旅の数え上げ.rs | 旅の数え上げ.rs |
| 旅の数え上げの仕様.rs | 旅の数え上げtests.rs |
| 旅の数え上げtest準備.rs | 旅の数え上げtest準備.rs |
| 経路の開閉と旅行者の歩行.rs | 経路の開閉と旅行者の歩行tests.rs |
| 経路の開閉の出来事と予定.rs | 経路の開閉の出来事と予定tests.rs |
| 経路の開閉の数え上げ.rs | 経路の開閉の数え上げ.rs |
| 経路の開閉の数え上げの仕様.rs | 経路の開閉の数え上げtests.rs |

私は、元の `src/tests.rs` の宣言を、新しい `src/テストツール.rs` と `src/テストツール/仕様.rs` の宣言へ置き換えた。新しい宣言は全部 `#[path]` を持ち、宣言元のディレクトリを基準に対象を指す。移したファイルの `use` と `super::` は、兄弟の配置を保ったため変更していない。

## 判断に迷った点

- `旅の数え上げtests.rs` と `経路の開閉の数え上げtests.rs` は、末尾の `tests` を外すと領域のファイルと同名になる。私は、領域のファイルと準備のファイルをそのまま残し、テスト2ファイルの末尾を「の仕様」にした。
- `単精度のビットの並びdef.rs` は `旅の数え上げtest準備.rs` が使い、その準備を旅の数え上げのテストが使う。私は、このファイルも一緒に移した。
- CLAUDE.md の一般の命名規則はテストの末尾を `tests` とするが、今回の依頼と節「ME」は末尾の `tests` を外すよう命じている。私は、今回の明示的な命令を優先した。
- 仕分けの表は移動元を記録するファイル欄を維持し、指定どおり18行の区分と理由だけを変えた。私は、ほかの行を変えていない。
- 私は、既存のコメント本文を維持した。既存のコメントには移動前から別名の試験ファイルを指す箇所があるが、今回の本文の保持と編集範囲の指定に従い、その修正を加えていない。

## 確認したこと

私は、移設した12ファイルについて、冒頭に加えた設計正本への参照1行を除き、移設前の本文と完全一致することを確認した。私は、テストが6ファイル18件であること、宣言先のファイルが実在すること、物理の名前と論理のモジュール名が一致すること、`use super::` の兄弟モジュールが実在することを確認した。移した12ファイルは、空行とコメントだけの行を除いて最大94行である。新しい宣言の2ファイルも100行以内である。

私は、文書3ファイルが指定されたパスの文字列だけの変更であること、仕分けの表が18行の区分と理由だけの変更であること、`lib.rs` がテストのモジュール宣言だけの変更であることを照合した。私は、対象の差分に `git diff --check` で空白のエラーが無いことを確認した。

私は、依頼に従って cargo・npm・ビルド・コンパイル・テスト・fmt・GUI操作を実行していない。私は、git add・コミット・git reset・git checkout・git stash を実行していない。コンパイルとテストの合否は未確認である。

この変更は、`_doc/設計/仮のゲームとエンジンのテストの掃除の実装の設計.md` の節「ME」が定めた移設に沿う。私は、既存機能の内部の書き換えを行っていない。

## 大佐へ渡す範囲外の台帳と参照

私は、次の台帳と用語文書を編集していない。

- `xtask/src/conform/足場テストの検査/置き場の外のテストの台帳.rs:23` の `("blitz_esca", 18)` は、移設後に置き場の外のテストが0件になるため、大佐の統合作業で更新する必要がある。
- `_doc/計画/ユビキタス言語/ゲーム実行/裁定待ちの語/blitz_esca/経路の開閉と旅行者の歩行.md:10`・`:12` は、今回移した領域とテストの旧パスを持つ。
- `_doc/計画/ユビキタス言語/ゲーム実行/裁定待ちの語/blitz_esca/地点と経路.md:24`・`:37` は、今回移したテストと準備の旧パスを持つ。
- `_doc/計画/ユビキタス言語/ゲーム実行/裁定待ちの語/blitz_esca/tests.md:10` は、今回移した領域とテストの旧パスを持つ。
- `_doc/計画/ユビキタス言語/裁定待ちの語の見出しごとの説明.md:15` は、旧ディレクトリ `crates/blitz_esca/src/tests/` を記載している。
- `_doc/計画/ユビキタス言語/共通/裁定待ちの語/blitz_esca/tests.md:10` は、今回の移設前から存在しない `現在地のビット表現def.rs` の旧パスを持つ。
