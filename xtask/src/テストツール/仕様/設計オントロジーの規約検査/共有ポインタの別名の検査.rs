//! @contract @see 共有ポインタの別名の検査の仕様は、純粋データ規約の対象の型を持つクレートで `Arc`・`Rc`・`Weak` を `use … as` や `type` の別名にすることを、可視性の修飾に依らず違反にすることを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭

use super::設計オントロジーの規約検査test準備::違反の説明が期待どおりであることを確かめる;

const 別名の違反: &str = "共有ポインタ(`Arc`・`Rc`・`Weak`)を `use … as` や `type` の別名にしない";

const 共有される地図: &str = "pub struct 地図 {\n    つながり: Vec<u8>,\n}\nimpl M共有される不変Data for 地図 {}\n";

struct 見本 {
    見本の名前: &'static str,
    別名の宣言: &'static str,
    別名を別のファイルに置く: bool,
}

// @explain 別名の宣言の後に、地図を `共有<地図>` か `共有の地図` のフィールドで持つ規則を置いた内容。
fn 別名を使う規則(前置き: &str, 型の表記: &str) -> String {
    format!("{前置き}{共有される地図}pub struct 規則 {{\n    地図: {型の表記},\n}}\nimpl M不変Data for 規則 {{}}\nimpl MStateMachineReadOnlyInput for 規則 {{}}\n")
}

#[test]
fn 共有ポインタを別名にするuseのasとtypeを可視性の修飾に依らず違反にする() {
    let 見本一覧 = [
        見本 {
            見本の名前: "Rc を use as で別名にする",
            別名の宣言: "use std::rc::Rc as 共有;\n",
            別名を別のファイルに置く: false,
        },
        見本 {
            見本の名前: "Arc を use as で別名にする",
            別名の宣言: "use std::sync::Arc as 共有;\n",
            別名を別のファイルに置く: false,
        },
        見本 {
            見本の名前: "波括弧の群の中で Weak を別名にする",
            別名の宣言: "use std::sync::{\n    Weak as 共有,\n};\n",
            別名を別のファイルに置く: false,
        },
        見本 {
            見本の名前: "Rc を右辺に持つ type の別名を別のファイルに置く",
            別名の宣言: "type 共有の地図 = Rc<地図>;\n",
            別名を別のファイルに置く: true,
        },
        見本 {
            見本の名前: "修飾した Arc を右辺に持つ type の別名を別のファイルに置く",
            別名の宣言: "pub(crate) type 共有<T> = std::sync::Arc<T>;\n",
            別名を別のファイルに置く: true,
        },
        見本 {
            見本の名前: "改行を挟んだ type の別名を別のファイルに置く",
            別名の宣言: "pub type 共有の地図 =\n    Arc<地図>;\n",
            別名を別のファイルに置く: true,
        },
        見本 {
            見本の名前: "pub(in …) 付きの use as",
            別名の宣言: "pub(in crate::x) use std::rc::Rc as 共有;\n",
            別名を別のファイルに置く: false,
        },
        見本 {
            見本の名前: "pub(self) 付きの type",
            別名の宣言: "pub(self) type 共有<T> = Rc<T>;\n",
            別名を別のファイルに置く: false,
        },
        見本 {
            見本の名前: "属性と pub(in …) 付きの type",
            別名の宣言: "#[allow(unused)] pub(in super::y) type 共有<T> = Rc<T>;\n",
            別名を別のファイルに置く: false,
        },
    ];
    for 見本 in 見本一覧 {
        let ソース一覧 = if 見本.別名を別のファイルに置く {
            vec![("crates/a/src/x.rs", 別名を使う規則("", "共有の地図")), ("crates/a/src/y.rs", 見本.別名の宣言.to_string())]
        } else {
            vec![("crates/a/src/x.rs", 別名を使う規則(見本.別名の宣言, "共有<地図>"))]
        };
        違反の説明が期待どおりであることを確かめる(見本.見本の名前, ソース一覧, &[&[別名の違反]]);
    }
}
