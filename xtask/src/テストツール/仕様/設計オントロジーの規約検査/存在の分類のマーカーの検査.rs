//! @contract @see 存在の分類のマーカーの仕様は、`MEntity` と `M可変Entity` を名乗る型に、純粋データ規約も可変参照メソッドの禁止も課さないことを守る。
//! 参照: `_doc/設計/設計オントロジー.md`「2.5.3 機械検証の範囲」

use super::設計オントロジーの規約検査test準備::{ソース, 違反の説明一覧};

#[test]
fn 存在の分類のマーカーの正規形の実装は違反にならず可変参照メソッドも純粋データ規約も課さない() {
    let ソース一覧 = vec![ソース(
        "crates/a/src/x.rs",
        "pub struct 旅行者 {\n    識別子: 旅行者の識別子,\n    体力: std::cell::Cell<u32>,\n}\nimpl MEntity for 旅行者 {\n    type 識別子 = 旅行者の識別子;\n    fn 識別子(&self) -> &旅行者の識別子 {\n        &self.識別子\n    }\n}\nimpl blitz_design::M可変Entity for 旅行者 {}\nimpl 旅行者 {\n    pub fn 回復する(&mut self) {}\n}\n",
    )];
    assert!(違反の説明一覧(ソース一覧).is_empty());
}
