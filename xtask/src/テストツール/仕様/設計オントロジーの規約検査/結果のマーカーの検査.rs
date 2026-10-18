//! 結果のマーカー(`MResult`)の仕様は、結果が判別型(列挙)であり、正本の完全に修飾した `std::result::Result` への包括の実装だけが定義をたどらない特例であり、純粋データ規約を課さないことを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭、`_doc/設計/設計オントロジー.md`「2.6.1 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::違反の説明が期待どおりであることを確かめる;

struct 見本 {
    見本の名前: &'static str,
    ソースのパス: &'static str,
    内容: &'static str,
    期待する説明: &'static [&'static [&'static str]],
}

fn 見本を確かめる(見本一覧: &[見本]) {
    for 見本 in 見本一覧 {
        違反の説明が期待どおりであることを確かめる(見本.見本の名前, vec![(見本.ソースのパス, 見本.内容.to_string())], 見本.期待する説明);
    }
}

#[test]
fn 正本の完全に修飾した標準のresultへの包括の実装だけを定義をたどらない特例にする() {
    見本を確かめる(&[
        見本 {
            見本の名前: "正本の標準の Result への包括の実装",
            ソースのパス: "crates/blitz_design/src/設計解釈マーカー.rs",
            内容: "pub trait MResult {}\nimpl<T, E> MResult for std::result::Result<T, E> {}\n",
            期待する説明: &[],
        },
    ]);
}

#[test]
fn 結果のマーカーを実装する独自の構造体は列挙型が必要の違反にする() {
    見本を確かめる(&[
        見本 {
            見本の名前: "独自の構造体",
            ソースのパス: "crates/a/src/x.rs",
            内容: "pub struct 何かの結果 { 値: u32 }\nimpl MResult for 何かの結果 {}\n",
            期待する説明: &[&["MResult `何かの結果` は enum 定義が必要です"]],
        },
        見本 {
            見本の名前: "正本のファイルに置いた Result という名前の独自の構造体",
            ソースのパス: "crates/blitz_design/src/設計解釈マーカー.rs",
            内容: "pub struct Result<T, E> { pub 成功: T, pub 失敗: E }\nimpl<T, E> MResult for Result<T, E> {}\n",
            期待する説明: &[&["MResult `Result` は enum 定義が必要です"]],
        },
    ]);
}

#[test]
fn 独自の列挙型への結果のマーカーの実装は純粋データ規約と可変参照メソッドの禁止を課されず成立する() {
    見本を確かめる(&[見本 {
        見本の名前: "参照を持ち可変参照メソッドを持つ独自の列挙型",
        ソースのパス: "crates/a/src/x.rs",
        内容: "pub enum 状態遷移の帰結<'a> { 成功(&'a u32), 失敗, 評価不能 }\nimpl MResult for 状態遷移の帰結<'_> {}\nimpl 状態遷移の帰結<'_> { pub fn 失敗にする(&mut self) {} }\n",
        期待する説明: &[],
    }]);
}
