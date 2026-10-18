//! 型の定義の探索の取り込み元の仕様は、実装の位置に定義が無いとき `use` 行と再公開をたどって取り込み元の定義を採り、同名の別の型へ推測で結び付けないことを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭「保証範囲」、`_doc/設計/設計オントロジー.md`「2.5.3 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

const 内部可変性を持つ定義: &str = "pub struct 位置 {\n    東: std::cell::Cell<f32>,\n}\n";

fn 内部可変性の違反だけが出る(ソース一覧: Vec<(std::path::PathBuf, String)>) {
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1, "{説明一覧:?}");
    assert!(説明一覧[0].contains("M不変Data `位置` の定義は内部可変性 `Cell` を持てません"), "{説明一覧:?}");
}

#[test]
fn useの波括弧の群とsuperの修飾で取り込んだ型の定義を採り同名の別クレートの型には結び付けない() {
    let 甲 = ソース("crates/a/src/x.rs", "pub struct 規則 {\n    速さ: std::cell::Cell<f32>,\n}\n");
    let 乙 = ソース("crates/b/src/x.rs", "pub struct 規則;\n");
    let 丙 = ソース("crates/a/src/z/w.rs", "use super::super::x::{他, 規則};\nimpl M不変Data for 規則 {}\nimpl MStateMachineReadOnlyInput for 規則 {}\n");
    let 説明一覧 = 違反の説明一覧(vec![甲, 乙, 丙]);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("M不変Data `規則` の定義は内部可変性 `Cell` を持てません"));
}

#[test]
fn useのasの別名で取り込んだ型への実装は取り込み元を求められない違反になる() {
    let 甲 = ソース("crates/a/src/x.rs", "pub struct 規則;\n");
    let 乙 = ソース("crates/a/src/y.rs", "use crate::x::規則 as 法則;\nimpl M不変Data for 法則 {}\nimpl MStateMachineReadOnlyInput for 法則 {}\n");
    let 説明一覧 = 違反の説明一覧(vec![甲, 乙]);
    assert!(!説明一覧.is_empty());
    assert!(説明一覧.iter().all(|説明| 説明.contains("`法則` の use の別名(as)からは取り込み元を求められない(別名を付けずに取り込む)")));
}

#[test]
fn 同じクレートの別モジュールに同名の型があっても別の型として扱い片方の違反を他方へ及ぼさない() {
    let 甲 = ソース("crates/a/src/x.rs", "pub struct 規則;\nimpl M不変Data for 規則 {}\nimpl MStateMachineReadOnlyInput for 規則 {}\n");
    let 乙 = ソース("crates/a/src/y.rs", "pub struct 規則 {\n    速さ: std::cell::Cell<f32>,\n}\n");
    assert!(違反の説明一覧(vec![甲, 乙]).is_empty());
}

#[test]
fn 再公開した親のモジュールから取り込んだ型は再公開をたどって定義を採る() {
    let 根 = ソース("crates/a/src/lib.rs", "mod 内;\npub use 内::位置;\n");
    let 内 = ソース("crates/a/src/内.rs", 内部可変性を持つ定義);
    let 実装 = ソース("crates/a/src/使う.rs", "use crate::位置;\nimpl M不変Data for 位置 {}\n");
    内部可変性の違反だけが出る(vec![根, 内, 実装]);
}

#[test]
fn 起点の予約語の無い取り込みは子のモジュールからの相対として読む() {
    let 根 = ソース("crates/a/src/lib.rs", "mod 内;\nuse 内::位置;\nimpl M不変Data for 位置 {}\n");
    let 内 = ソース("crates/a/src/内.rs", 内部可変性を持つ定義);
    内部可変性の違反だけが出る(vec![根, 内]);
}

#[test]
fn 子のモジュールとして無い最初の区切りは外部クレートの型として読む() {
    let 根 = ソース("crates/a/src/lib.rs", "use 他::位置;\nimpl M不変Data for 位置 {}\n");
    let 他 = ソース("crates/他/src/lib.rs", 内部可変性を持つ定義);
    内部可変性の違反だけが出る(vec![根, 他]);
}
