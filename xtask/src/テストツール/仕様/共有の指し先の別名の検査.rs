//! 共有の指し先の別名の検査の仕様は、純粋データ規約の対象の型を持つクレートで `Arc`・`Rc`・`Weak` を `use … as` や `type` の別名にすることを、可視性の修飾に依らず違反にすることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

const 別名の違反: &str = "共有の指し先(`Arc`・`Rc`・`Weak`)を `use … as` や `type` の別名にしない";

const 共有される地図: &str = "pub struct 地図 {\n    つながり: Vec<u8>,\n}\nimpl M共有される不変Data for 地図 {}\n";

// 前置き(別名の宣言)の後に、地図を `型の表記` のフィールドで持つ規則を置いた内容。
fn 別名を置いて地図を持つ規則(前置き: &str, 型の表記: &str) -> String {
    format!("{前置き}{共有される地図}pub struct 規則 {{\n    地図: {型の表記},\n}}\nimpl M不変Data for 規則 {{}}\nimpl MStateMachineReadOnlyInput for 規則 {{}}\n")
}

#[test]
fn 共有の指し先をuseのasで別名にすると違反にする() {
    for 前置き in ["use std::rc::Rc as 共有;\n", "use std::sync::Arc as 共有;\n", "use std::sync::{\n    Weak as 共有,\n};\n"] {
        let 説明一覧 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", &別名を置いて地図を持つ規則(前置き, "共有<地図>"))]);
        assert_eq!(説明一覧.len(), 1, "{前置き}: {説明一覧:?}");
        assert!(説明一覧[0].contains(別名の違反), "{説明一覧:?}");
    }
}

#[test]
fn 共有の指し先を右辺に持つtypeの別名は別のファイルに置いても違反にする() {
    for 別名 in ["type 共有の地図 = Rc<地図>;\n", "pub(crate) type 共有<T> = std::sync::Arc<T>;\n", "pub type 共有の地図 =\n    Arc<地図>;\n"] {
        let 説明一覧 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", &別名を置いて地図を持つ規則("", "共有の地図")), ソース("crates/a/src/y.rs", 別名)]);
        assert_eq!(説明一覧.len(), 1, "{別名}: {説明一覧:?}");
        assert!(説明一覧[0].contains(別名の違反), "{説明一覧:?}");
    }
}

#[test]
fn 可視性の修飾をどう書いても別名の文として読む() {
    for 前置き in ["pub(in crate::x) use std::rc::Rc as 共有;\n", "pub(self) type 共有<T> = Rc<T>;\n", "#[allow(unused)] pub(in super::y) type 共有<T> = Rc<T>;\n"] {
        let 説明一覧 = 違反の説明一覧(vec![ソース("crates/a/src/x.rs", &別名を置いて地図を持つ規則(前置き, "共有<地図>"))]);
        assert_eq!(説明一覧.len(), 1, "{前置き}: {説明一覧:?}");
        assert!(説明一覧[0].contains(別名の違反), "{説明一覧:?}");
    }
}
