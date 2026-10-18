//! 結果のマーカー(`MResult`)の仕様は、結果が判別型(列挙)であり、正本の完全に修飾した `std::result::Result` への包括の実装だけが定義をたどらない特例であり、純粋データ規約を課さないことを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭、`_doc/設計/設計オントロジー.md`「2.6.1 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

const 列挙型が必要の違反: &str = "MResult `何かの結果` は enum 定義が必要です";

#[test]
fn 正本の完全に修飾した標準のresultへの結果のマーカーの包括の実装だけは定義をたどらず違反にしない() {
    let ソース一覧 = vec![ソース("crates/blitz_design/src/設計解釈マーカー.rs", "pub trait MResult {}\nimpl<T, E> MResult for std::result::Result<T, E> {}\n")];
    assert!(違反の説明一覧(ソース一覧).is_empty());
}

#[test]
fn 正本のファイルに置いたresultという名前の独自の構造体への包括の実装は特例にせず列挙型が必要の違反にする() {
    let ソース一覧 = vec![ソース(
        "crates/blitz_design/src/設計解釈マーカー.rs",
        "pub struct Result<T, E> { pub 成功: T, pub 失敗: E }\nimpl<T, E> MResult for Result<T, E> {}\n",
    )];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("MResult `Result` は enum 定義が必要です"));
}

#[test]
fn 独自の列挙型への結果のマーカーの実装は純粋データ規約と可変参照メソッドの禁止を課されず成立する() {
    let ソース一覧 = vec![ソース(
        "crates/a/src/x.rs",
        "pub enum 状態遷移の帰結<'a> { 成功(&'a u32), 失敗, 評価不能 }\nimpl MResult for 状態遷移の帰結<'_> {}\nimpl 状態遷移の帰結<'_> { pub fn 失敗にする(&mut self) {} }\n",
    )];
    assert!(違反の説明一覧(ソース一覧).is_empty());
}

#[test]
fn 独自の構造体への結果のマーカーの実装は列挙型が必要の違反にする() {
    let ソース一覧 = vec![ソース("crates/a/src/x.rs", "pub struct 何かの結果 { 値: u32 }\nimpl MResult for 何かの結果 {}\n")];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains(列挙型が必要の違反));
}
