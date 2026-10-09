//! 設計オントロジーの構文検査の試験。ソースの断片から `クレート構文検査` を作り、説明関数を連ねて違反の件数と説明を確かめる。

use std::path::{Path, PathBuf};

use super::super::source_lexing::コードだけの行一覧;
use super::syntax_checker::クレート構文検査;

pub(super) fn ソース(名前: &str, 内容: &str) -> (PathBuf, Vec<String>) {
    (Path::new(名前).to_path_buf(), コードだけの行一覧(内容))
}

pub(super) fn 全部の説明関数を連ねた違反の説明一覧(ソース一覧: Vec<(PathBuf, Vec<String>)>) -> Vec<String> {
    クレート構文検査::生成する(ソース一覧)
        .すべてのコマンドが列挙型であること()
        .すべての規則が構造体であること()
        .すべての命令の組がコマンドだけをフィールドに持つ構造体であること()
        .すべての結果が列挙型であること()
        .すべての純粋データが参照と内部可変性を持たないこと()
        .純粋データの共有の指し先が共有される不変データだけを指すこと()
        .共有の指し先を別名にしていないこと()
        .共有の指し先の名前を標準の外から持ち込んでいないこと()
        .すべての引数オブジェクトが任意の値を持たないこと()
        .コマンドだけを並べた構造体が必須入力の束を名乗っていないこと()
        .排他の分類を同時に名乗っていないこと()
        .上位の分類を名乗る型が下位の分類のどれかを名乗っていること()
        .設計解釈マーカーを別名で取り込んでいないこと()
        .設計解釈マーカーの実装が正規形であること()
        .設計解釈マーカーを再公開していないこと()
        .設計解釈マーカーの実装が波括弧付きのモジュールの中に無いこと()
        .すべての実装の見出しを読めること()
        .違反一覧()
        .into_iter()
        .map(|違反| 違反.説明)
        .collect()
}

#[test]
fn 構文解析_規則を満たす型は違反にならない() {
    let ソース一覧 = vec![ソース(
        "crates/a/src/x.rs",
        "#[derive(Debug, Clone)]\npub struct 位置 {\n    pub 東: f32,\n}\nimpl M不変Data for 位置 {}\nimpl MModelState for 位置 {}\npub(crate) enum 意図 {\n    静止,\n}\nimpl M不変Data for 意図 {}\nimpl blitz_design::MCommand for 意図 {}\npub struct 規則;\nimpl M不変Data for 規則 {}\nimpl MStateMachineReadOnlyInput for 規則 {}\nimpl 位置 {\n    pub fn 東へ動かした位置(&self) -> Self {\n        self.clone()\n    }\n}\n",
    )];
    assert!(全部の説明関数を連ねた違反の説明一覧(ソース一覧).is_empty());
}

#[test]
fn 構文解析_m_commandとm_state_machine_read_only_inputの型定義を検証する() {
    let ソース一覧 = vec![ソース(
        "crates/a/src/x.rs",
        "pub struct 意図;\nimpl M不変Data for 意図 {}\nimpl MCommand for 意図 {}\npub enum 規則 {\n    甲,\n}\nimpl M不変Data for 規則 {}\nimpl MStateMachineReadOnlyInput for 規則 {}\n",
    )];
    let 説明一覧 = 全部の説明関数を連ねた違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 2);
    assert!(説明一覧[0].contains("MCommand `意図` は enum 定義が必要です"));
    assert!(説明一覧[1].contains("MStateMachineReadOnlyInput `規則` は struct 定義が必要です"));
}

#[test]
fn 構文解析_m不変_dataを実装する型は純粋データ規約を満たすこと() {
    let ソース一覧 = vec![ソース(
        "crates/a/src/x.rs",
        "pub struct 借り<'a> {\n    値: &'a f32,\n}\nimpl M不変Data for 借り<'_> {}\npub enum 事 {\n    起きた(std::sync::Mutex<u8>),\n}\nimpl M不変Data for 事 {}\nimpl MModelEvent for 事 {}\n",
    )];
    let 説明一覧 = 全部の説明関数を連ねた違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 2);
    assert!(説明一覧[0].contains("M不変Data `借り` の定義は参照(&)を持てません"));
    assert!(説明一覧[1].contains("M不変Data `事` の定義は内部可変性 `Mutex` を持てません"));
}

#[test]
fn 構文解析_観測を実装する型にも純粋データ規約を当てる() {
    let ソース一覧 = vec![ソース("crates/a/src/x.rs", "pub struct 移動の観測<'a> {\n    件数: &'a u32,\n}\nimpl M観測結果 for 移動の観測<'_> {}\n")];
    let 説明一覧 = 全部の説明関数を連ねた違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("M観測結果 `移動の観測` の定義は参照(&)を持てません"));
}

#[test]
fn 構文解析_定義が見つからない型を違反にする() {
    let ソース一覧 = vec![ソース("crates/a/src/x.rs", "impl M不変Data for 幻 {}\nimpl MCommand for 幻 {}\n")];
    let 説明一覧 = 全部の説明関数を連ねた違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 2);
    assert!(説明一覧[0].contains("MCommand `幻` の定義(struct/enum)が見つかりません"));
    assert!(説明一覧[1].contains("M不変Data `幻` の定義(struct/enum)が見つかりません"));
}

#[test]
fn 構文解析_コメントと文字列の中に書かれた同じ文字列は数えない() {
    let ソース一覧 = vec![ソース(
        "crates/a/src/x.rs",
        "/// &mut self は持たない\npub struct 位置; // RefCell は使わない\nimpl M不変Data for 位置 {}\nimpl MModelEvent for 位置 {}\nimpl 位置 {\n    pub fn 名前(&self) -> &'static str {\n        \"&mut self\"\n    }\n}\n",
    )];
    assert!(全部の説明関数を連ねた違反の説明一覧(ソース一覧).is_empty());
}
