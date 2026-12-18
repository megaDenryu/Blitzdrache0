//! @explain 見本の固定の仕方: 見本の状態を、SengenEgui のメソッドでどう固定して見せるかの区別。
//! 見本を作る側は、状態ごとの固定の仕方を `見本の状態::固定の仕方を判定する` の呼び出しから得て、`_` の分岐を持たない `match` で受ける。

use blitz_design::{MValueObject, M不変Data};
use sengen_egui::部品の見た目の状態Kind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 見本の固定の仕方 {
    /// @explain 部品をそのまま置く。
    ふだん,
    選ばれている,
    /// @explain 使えない範囲の中へ置く。
    使えない,
    /// @external @explain SengenEgui の `部品の見た目を固定する` で、ポインタもフォーカスも無いまま、指定した状態の見た目で描く。
    見た目の固定(部品の見た目の状態Kind),
}
impl M不変Data for 見本の固定の仕方 {}
impl MValueObject for 見本の固定の仕方 {}
