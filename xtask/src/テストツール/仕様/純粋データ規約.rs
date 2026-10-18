//! 純粋データ規約の仕様は、データの役割を名乗る型の定義が参照と内部可変性を持たないことを、役割の実装からたどった定義に当て、同じ型の違反を1回だけ報告することを守る。
//! 参照: `xtask/src/conform/設計オントロジーの規約検査.rs` の冒頭、`_doc/設計/設計オントロジー.md`「2.5.3 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

#[test]
fn 不変データを実装する型の定義が参照と内部可変性を持つと違反にする() {
    let ソース一覧 = vec![ソース(
        "crates/a/src/x.rs",
        "pub struct 借り<'a> {\n    値: &'a f32,\n}\nimpl M不変Data for 借り<'_> {}\npub enum 事 {\n    起きた(std::sync::Mutex<u8>),\n}\nimpl M不変Data for 事 {}\nimpl MModelEvent for 事 {}\n",
    )];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 2);
    assert!(説明一覧[0].contains("M不変Data `借り` の定義は参照(&)を持てません"));
    assert!(説明一覧[1].contains("M不変Data `事` の定義は内部可変性 `Mutex` を持てません"));
}

#[test]
fn 観測結果を名乗る型にも純粋データ規約を当てて参照を持つと違反にする() {
    let ソース一覧 = vec![ソース("crates/a/src/x.rs", "pub struct 移動の観測<'a> {\n    件数: &'a u32,\n}\nimpl M観測結果 for 移動の観測<'_> {}\n")];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("M観測結果 `移動の観測` の定義は参照(&)を持てません"));
}

#[test]
fn 不変データの実装が無く役割の実装だけの型にも純粋データ規約を当てる() {
    let ソース一覧 = vec![ソース(
        "crates/a/src/x.rs",
        "pub enum 意図<'a> {\n    向く(&'a f32),\n}\nimpl MCommand for 意図<'_> {}\npub struct 信号 {\n    値: std::cell::Cell<u8>,\n}\nimpl MUninterpretedInput for 信号 {}\nimpl MRawInput for 信号 {}\n",
    )];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 2);
    assert!(説明一覧[0].contains("MCommand `意図` の定義は参照(&)を持てません"));
    assert!(説明一覧[1].contains("MUninterpretedInput `信号` の定義は内部可変性 `Cell` を持てません"));
}

#[test]
fn 同じ型が複数の役割を持っても純粋データ規約の違反は1回だけ報告する() {
    let ソース一覧 = vec![ソース(
        "crates/a/src/x.rs",
        "pub struct 位置 {\n    値: std::cell::RefCell<f32>,\n}\nimpl M不変Data for 位置 {}\nimpl MModelState for 位置 {}\nimpl MUninterpretedInput for 位置 {}\nimpl MRawInput for 位置 {}\n",
    )];
    let 説明一覧 = 違反の説明一覧(ソース一覧);
    assert_eq!(説明一覧.len(), 1);
    assert!(説明一覧[0].contains("M不変Data `位置` の定義は内部可変性 `RefCell` を持てません"));
}
