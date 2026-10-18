//! 標準の外の共有の指し先の名前の検査の仕様は、純粋データ規約の対象の型を持つクレートで、`Arc`・`Rc`・`Weak` の名前を標準の表記以外から持ち込むこと、読み切れない `use` 文にすること、その名前の型を定義することを違反にすることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

const 取り込みの違反: &str = "共有の指し先の名前(`Arc`・`Rc`・`Weak`)を標準の表記";
const 読み切れない取り込みの違反: &str = "を含む `use` 文を読み切れない";
const 定義の違反: &str = "共有の指し先の名前(`Arc`・`Rc`・`Weak`)で型を定義しない";

const 共有される地図: &str = "pub struct 地図 {\n    つながり: Vec<u8>,\n}\nimpl M共有される不変Data for 地図 {}\n";

// 前置きの後に、地図を修飾の無い `Arc<地図>` のフィールドで持つ規則を置いた内容を検査した違反の説明。
fn 前置きの違反の説明一覧(前置き: &str) -> Vec<String> {
    let 内容 = format!("{前置き}{共有される地図}pub struct 規則 {{\n    地図: Arc<地図>,\n}}\nimpl M不変Data for 規則 {{}}\nimpl MStateMachineReadOnlyInput for 規則 {{}}\n");
    違反の説明一覧(vec![ソース("crates/a/src/x.rs", &内容)])
}

#[test]
fn 共有の指し先の名前を標準の外から取り込むと違反にする() {
    for 前置き in [
        "use crate::自前::Arc;\n",
        "pub(in crate::x) use crate::自前::{Arc, 設定};\n",
        "use crate::自前::共有 as Arc;\n",
        "use crate::自前::Rc;\n",
        "use std::sync::{\n    Mutex,\n    Weak as Rc,\n};\n",
    ] {
        let 説明一覧 = 前置きの違反の説明一覧(前置き);
        assert!(説明一覧.iter().any(|説明| 説明.contains(取り込みの違反)), "{前置き}: {説明一覧:?}");
    }
}

#[test]
fn 共有の指し先の名前を含む読み切れない取り込みの文は違反にする() {
    for 前置き in ["use crate::自前::{Arc}::甲;\n", "use crate::自前::{Arc, $名前};\n"] {
        let 説明一覧 = 前置きの違反の説明一覧(前置き);
        assert_eq!(説明一覧.len(), 1, "{前置き}: {説明一覧:?}");
        assert!(説明一覧[0].contains(読み切れない取り込みの違反), "{説明一覧:?}");
    }
}

#[test]
fn 共有の指し先の名前で型を定義すると違反にする() {
    for 前置き in ["pub struct Arc<T>(T);\n", "#[derive(Clone)] pub(crate) enum Rc {\n    甲,\n}\n", "union Weak {\n    値: u8,\n}\n"] {
        let 説明一覧 = 前置きの違反の説明一覧(前置き);
        assert_eq!(説明一覧.len(), 1, "{前置き}: {説明一覧:?}");
        assert!(説明一覧[0].contains(定義の違反), "{説明一覧:?}");
    }
}
