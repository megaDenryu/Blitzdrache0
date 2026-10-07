//! 文字列リテラルが、モジュールの宣言に付けた `#[path = "..."]` の値かの判定と、その値が指すファイルの解き方。
//! 受け取るのは字句の断片の並びとリテラルの添字、または宣言元のファイルと値であり、返すのは真偽と解いたファイルである。
//!
//! `#[path]` の値は、宣言元のファイルが置かれたディレクトリからの相対で、そのモジュール自身のファイルを指す。
//! 別々のディレクトリにある同じ名前のファイルは別のファイルであり、名前が重なっても片方だけを直す食い違いは起きない。
//! 値の指すファイルが在ることはコンパイラが確かめ、値がモジュール名と合うことはモジュールの構造の検査が確かめる。
//! 判定はコードの断片だけで行う。リテラルの直前のコードが `#[path =` で終わり、直後のコードが `]` で始まるときに属性の値とみなす。

use std::path::{Component, Path, PathBuf};

use crate::conform::source_lexing::{字句の区分, 字句の断片};

pub(super) fn 属性の値か(断片一覧: &[字句の断片], 添字: usize) -> bool {
    let 直前 = 添字.checked_sub(1).and_then(|前| 断片一覧.get(前));
    let 直後 = 断片一覧.get(添字 + 1);
    let 直前が属性の始まり = 直前.is_some_and(|断片| 断片.区分 == 字句の区分::コード && 空白を除いた末尾(&断片.中身).ends_with("#[path="));
    let 直後が属性の終わり = 直後.is_some_and(|断片| 断片.区分 == 字句の区分::コード && 断片.中身.trim_start().starts_with(']'));
    直前が属性の始まり && 直後が属性の終わり
}

/// 宣言元のファイルの置き場から値を繋ぎ、`.` と `..` を字面のまま畳んだファイル。
pub(super) fn 指すファイルを解く(宣言元: &Path, 値: &str) -> PathBuf {
    let mut 解いたファイル = PathBuf::new();
    for 部品 in 宣言元.parent().unwrap_or(Path::new("")).join(値).components() {
        match 部品 {
            Component::CurDir => {}
            Component::ParentDir => {
                解いたファイル.pop();
            }
            ほか => 解いたファイル.push(ほか),
        }
    }
    解いたファイル
}

// 属性の始まりの判定のため、末尾の行の空白を除いた並び。`#[path = ` と `#[path=` を同じに見る。
fn 空白を除いた末尾(コード: &str) -> String {
    let 末尾の行 = コード.rsplit('\n').next().unwrap_or_default();
    末尾の行.chars().filter(|文字| !文字.is_whitespace()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conform::source_lexing::字句へ分ける;

    fn 値の判定一覧(原文: &str) -> Vec<(String, bool)> {
        let 断片一覧 = 字句へ分ける(原文);
        断片一覧
            .iter()
            .enumerate()
            .filter(|(_, 断片)| 断片.区分 == 字句の区分::文字列リテラル)
            .map(|(添字, 断片)| (断片.中身.clone(), 属性の値か(&断片一覧, 添字)))
            .collect()
    }

    #[test]
    fn モジュールの宣言の属性の値だけを値とみなす() {
        let 原文 = "#[path = \"a/b.rs\"]\nmod b;\nconst 名: &str = \"c.rs\";\n#[doc = \"d.rs\"]\nmod d;\n#[path=\"e.rs\"] mod e;";
        let 一覧 = 値の判定一覧(原文);
        assert_eq!(一覧, vec![("a/b.rs".to_string(), true), ("c.rs".to_string(), false), ("d.rs".to_string(), false), ("e.rs".to_string(), true)]);
    }

    #[test]
    fn 値は宣言元の置き場から解き親への移動を畳む() {
        assert_eq!(指すファイルを解く(Path::new("crates/x/src/lib.rs"), "y/z.rs"), PathBuf::from("crates/x/src/y/z.rs"));
        assert_eq!(指すファイルを解く(Path::new("crates/x/src/lib.rs"), "../w.rs"), PathBuf::from("crates/x/w.rs"));
        assert_ne!(指すファイルを解く(Path::new("crates/x/src/a.rs"), "a/m.rs"), 指すファイルを解く(Path::new("crates/y/src/a.rs"), "a/m.rs"));
    }
}
