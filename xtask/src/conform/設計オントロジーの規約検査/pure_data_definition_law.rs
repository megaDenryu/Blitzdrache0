//! 純粋データの役割を持つ型の定義に当てる禁止事項。受け取るのは採った定義の本文、返すのは破った規約の説明の一覧である。
//!
//! 禁じる構文の一覧と、破れ1件ごとの報告の文言をこのモジュールだけが持つ。構文検査の型が持つと、
//! ソースを走査して定義を採るという責務と、採った本文へ当てる規約の中身が同じ型へ溜まる。
//! 状態を1つも持たない規約であるため、フィールドの無い型へ包まず自由関数で置く(参照: グローバルCLAUDE.md「Rustの書き方の選択」条5(a))。
//! 参照は、プログラムが終わるまで変わらない文字列の定数 `&'static str` だけを数えない(2026-10-09 のオーナー裁定。PR #226 の判断事項1(a))。
//! 借りる参照を禁じる理由(借りた先より長く生きられず、値として持ち運べなくなる)が `'static` の参照には当てはまらないためである。
//! 例外は `&'static str` に限り、`&'static [u8]` などほかの `&'static T` と、`&'a str`・`&'static mut str` は参照として数える。
//! 参照: `_doc/設計/設計オントロジー.md` 第2節と 2.5.3 の共通の法則3。

use super::identifier_boundary::識別子の文字か;

/// 定義が持ってはならない内部可変性の型。名前が現れることで判定するため、修飾を書いた表記にも当たる。
const 内部可変性の型一覧: [&str; 5] = ["RefCell", "Mutex", "RwLock", "Cell", "Atomic"];

/// 定義の本文が参照・生ポインタ・内部可変性を持つときの説明。どれも持たなければ空である。
pub fn 定義が破った純粋データの規約の説明一覧(定義: &str) -> Vec<String> {
    let mut 説明一覧 = Vec::new();
    if 数える参照を持つか(定義) {
        説明一覧.push("の定義は参照(&)を持てません(持ってよい参照は文字列の定数 `&'static str` だけです)".to_string());
    }
    if 定義.contains("*const") || 定義.contains("*mut") {
        説明一覧.push("の定義は生ポインタを持てません".to_string());
    }
    if let Some(型) = 内部可変性の型一覧.iter().find(|型| 定義.contains(*型)) {
        説明一覧.push(format!("の定義は内部可変性 `{型}` を持てません"));
    }
    説明一覧
}

// 定義の本文の `&` のうち、文字列の定数 `&'static str` でないものが1つでもあるか。
fn 数える参照を持つか(定義: &str) -> bool {
    定義.match_indices('&').any(|(位置, _)| !文字列の定数の参照か(&定義[位置 + 1..]))
}

// `&` の直後の表記が、寿命 `'static` と識別子 `str` をこの順に続けた形か。`'static` の後ろの `mut` と、`str` に続く識別子の文字(`string` など)は当たらない。
fn 文字列の定数の参照か(アンパサンドの後ろ: &str) -> bool {
    アンパサンドの後ろ
        .trim_start()
        .strip_prefix("'static")
        .filter(|残り| 残り.starts_with(char::is_whitespace))
        .and_then(|残り| 残り.trim_start().strip_prefix("str"))
        .is_some_and(|残り| 残り.chars().next().is_none_or(|文字| !識別子の文字か(文字)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 参照と生ポインタと内部可変性をそれぞれ1件の説明にする() {
        assert!(定義が破った純粋データの規約の説明一覧("struct 位置 { 東: f32 }").is_empty());
        assert_eq!(定義が破った純粋データの規約の説明一覧("struct 借り<'a> { 元: &'a str }").len(), 1);
        assert_eq!(定義が破った純粋データの規約の説明一覧("struct 生ポインタ持ち { 先: *const u8 }").len(), 1);
        assert_eq!(定義が破った純粋データの規約の説明一覧("struct 箱 { 中: RefCell<u8> }").len(), 1);
    }

    #[test]
    fn 文字列の定数の参照だけを参照に数えない() {
        for 定義 in [
            "struct 名前(&'static str);",
            "struct 部品 { 安定id: &'static str, 表示名: Option<&'static str> }",
            "enum 種類 { 名前(&'static  str) }",
            "struct 一覧 { 名前: [&'static str; 2] }",
        ] {
            assert!(定義が破った純粋データの規約の説明一覧(定義).is_empty(), "{定義}");
        }
    }

    #[test]
    fn 文字列の定数でない参照は数える() {
        for 定義 in [
            "struct 生のバイト(&'static [u8]);",
            "struct 借り<'a> { 名前: &'a str }",
            "struct 書き換え(&'static mut str);",
            "struct 文字列(&'static string::X);",
            "struct 二重(&&'static str);",
            "struct 混在 { 名前: &'static str, 位置: &'static 位置 }",
            "struct 寿命の名前(&'staticstr);",
        ] {
            assert_eq!(定義が破った純粋データの規約の説明一覧(定義).len(), 1, "{定義}");
        }
    }
}
