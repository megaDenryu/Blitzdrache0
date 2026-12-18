//! @proof @rejected @purpose @see 公開パラメータの値Kind: 宣言が受け入れる値と、置いた値が同じ種類かを比べるための値。宣言の許す範囲からも、公開パラメータの値からも求める。
//! 型を求める材料は、宣言の許す範囲(`Eq` を持たない(浮動小数の)数値の端を持つ)の代わりに、この種類だけを持つ。材料を比べられる値にするためである。
//! 参照: `_doc/設計/プレハブの公開パラメータの実装の設計.md` の決め4(値の適用の規則)。

use blitz_design::{MValueObject, M不変Data};
use blitz_game_catalog::コンポーネントの欄の値Kind;

/// @proof 公開パラメータの値Kindとは、宣言が受け入れる値と置いた値が同じ種類かを比べるための、欄の値の種類か、プレハブの参照かの別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 公開パラメータの値Kind {
    /// @proof ゲームのコンポーネントの欄の値の種類。中身は目録の欄の値の種類である。
    欄の値(コンポーネントの欄の値Kind),
    プレハブの参照,
}

impl M不変Data for 公開パラメータの値Kind {}
impl MValueObject for 公開パラメータの値Kind {}
