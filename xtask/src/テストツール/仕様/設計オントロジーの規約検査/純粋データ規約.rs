//! @contract @see 純粋データ規約の仕様は、データの役割を名乗る型の定義が参照と生ポインタと内部可変性を持たないことを、役割の実装からたどった定義に当て、同じ型の違反を1回だけ報告することを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭、`_doc/設計/設計オントロジー.md`「2.5.3 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::違反の説明が期待どおりであることを確かめる;

struct 見本 {
    見本の名前: &'static str,
    内容: &'static str,
    期待する説明: &'static [&'static [&'static str]],
}

fn 見本を確かめる(見本一覧: &[見本]) {
    for 見本 in 見本一覧 {
        違反の説明が期待どおりであることを確かめる(見本.見本の名前, vec![("crates/a/src/x.rs", 見本.内容.to_string())], 見本.期待する説明);
    }
}

#[test]
fn データの役割を名乗る型の定義が参照と生ポインタと内部可変性を持つと違反にする() {
    見本を確かめる(&[
        見本 {
            見本の名前: "不変データを実装する型",
            内容: "pub struct 借り<'a> {\n    値: &'a f32,\n}\nimpl M不変Data for 借り<'_> {}\npub enum 事 {\n    起きた(std::sync::Mutex<u8>),\n}\nimpl M不変Data for 事 {}\nimpl MModelEvent for 事 {}\n",
            期待する説明: &[&["M不変Data `借り` の定義は参照(&)を持てません"], &["M不変Data `事` の定義は内部可変性 `Mutex` を持てません"]],
        },
        見本 {
            見本の名前: "観測結果を名乗る型",
            内容: "pub struct 移動の観測<'a> {\n    件数: &'a u32,\n}\nimpl M観測結果 for 移動の観測<'_> {}\n",
            期待する説明: &[&["M観測結果 `移動の観測` の定義は参照(&)を持てません"]],
        },
        見本 {
            見本の名前: "不変データの実装が無く役割の実装だけの型",
            内容: "pub enum 意図<'a> {\n    向く(&'a f32),\n}\nimpl MCommand for 意図<'_> {}\npub struct 信号 {\n    値: std::cell::Cell<u8>,\n}\nimpl MUninterpretedInput for 信号 {}\nimpl MRawInput for 信号 {}\n",
            期待する説明: &[&["MCommand `意図` の定義は参照(&)を持てません"], &["MUninterpretedInput `信号` の定義は内部可変性 `Cell` を持てません"]],
        },
        見本 {
            見本の名前: "共有される不変データを実装する型が共有を名乗らない型を指す Arc を持つ",
            内容: "pub struct 名簿 {\n    人数: u8,\n}\npub struct 地図 {\n    名簿: Arc<名簿>,\n}\nimpl M共有される不変Data for 地図 {}\n",
            期待する説明: &[&["M共有される不変Data `地図` の定義の `Arc<名簿>` の中身 `名簿` が `M共有される不変Data` を名乗っていない"]],
        },
        見本 {
            見本の名前: "共有される不変データを実装する型が内部可変性を持つ",
            内容: "pub struct 地図 {\n    数: RefCell<u8>,\n}\nimpl M共有される不変Data for 地図 {}\n",
            期待する説明: &[&["M共有される不変Data `地図` の定義は内部可変性 `RefCell` を持てません"]],
        },
        見本 {
            見本の名前: "データの役割を名乗る型が生ポインタを持つ",
            内容: "pub struct 先 {\n    値: *const u8,\n}\nimpl M不変Data for 先 {}\n",
            期待する説明: &[&["M不変Data `先` の定義は生ポインタを持てません"]],
        },
        見本 {
            見本の名前: "データの役割を名乗る型が文字列の定数でない &'static の参照(バイト列)を持つ",
            内容: "pub struct 生のバイト(&'static [u8]);\nimpl M不変Data for 生のバイト {}\n",
            期待する説明: &[&["M不変Data `生のバイト` の定義は参照(&)を持てません"]],
        },
        見本 {
            見本の名前: "データの役割を名乗る型が &'static mut の参照(str)を持つ",
            内容: "pub struct 書き換え(&'static mut str);\nimpl M不変Data for 書き換え {}\n",
            期待する説明: &[&["M不変Data `書き換え` の定義は参照(&)を持てません"]],
        },
        見本 {
            見本の名前: "データの役割を名乗る型が参照の参照を持つ",
            内容: "pub struct 二重(&&'static str);\nimpl M不変Data for 二重 {}\n",
            期待する説明: &[&["M不変Data `二重` の定義は参照(&)を持てません"]],
        },
        見本 {
            見本の名前: "データの役割を名乗る型が寿命の後ろに識別子が続く参照を持つ",
            内容: "pub struct 寿命の名前(&'staticstr);\nimpl M不変Data for 寿命の名前 {}\n",
            期待する説明: &[&["M不変Data `寿命の名前` の定義は参照(&)を持てません"]],
        },
        見本 {
            見本の名前: "文字列の定数でない参照・混在する参照と位置・*mut の生ポインタを持つ型",
            内容: "pub struct 文字列(&'static string::X);\nimpl M不変Data for 文字列 {}\npub struct 混在 { 名前: &'static str, 位置: &'static 位置 }\nimpl M不変Data for 混在 {}\npub struct 可変の先 {\n    値: *mut u8,\n}\nimpl M不変Data for 可変の先 {}\n",
            期待する説明: &[
                &["M不変Data `文字列` の定義は参照(&)を持てません"],
                &["M不変Data `混在` の定義は参照(&)を持てません"],
                &["M不変Data `可変の先` の定義は生ポインタを持てません"],
            ],
        },
        見本 {
            見本の名前: "参照も生ポインタも内部可変性も持たない型は違反を出さない",
            内容: "pub struct 位置 {\n    東: f32,\n}\nimpl M不変Data for 位置 {}\n",
            期待する説明: &[],
        },
    ]);
}

#[test]
fn 同じ型が複数の役割を持っても純粋データ規約の違反は1回だけ報告する() {
    見本を確かめる(&[見本 {
        見本の名前: "4つの役割を名乗る型",
        内容: "pub struct 位置 {\n    値: std::cell::RefCell<f32>,\n}\nimpl M不変Data for 位置 {}\nimpl MModelState for 位置 {}\nimpl MUninterpretedInput for 位置 {}\nimpl MRawInput for 位置 {}\n",
        期待する説明: &[&["M不変Data `位置` の定義は内部可変性 `RefCell` を持てません"]],
    }]);
}
