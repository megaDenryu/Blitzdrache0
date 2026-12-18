//! @explain 混ぜる割合: 属性を混ぜるとき、入力の要素1つの値が出力に占める割合。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 混ぜる割合とは、複数の入力の要素の値を混ぜるとき、その要素の値が出力に占める割合のことである。0 より大きく 1 以下の有限の実数である。
/// 割合を付けた番号Listの中で、全部の割合の和が 1 になるように作られ、このクレートの外は読むメソッドだけを使える。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 混ぜる割合(f64);

// @explain @purpose 注意: 値は有限の実数だけなので、自分との比較が必ず等しくなり、`Eq` の条件(反射律)を満たす。`要素の引き継ぎ` が `Eq` を実装するために要る。
impl Eq for 混ぜる割合 {}

impl M不変Data for 混ぜる割合 {}
impl MValueObject for 混ぜる割合 {}

impl 混ぜる割合 {
    // @explain @contract 割合を作る。前提: 0 より大きく 1 以下の有限の実数である(割合を付けた番号Listが、重みを和で割った値を渡す)。
    pub(super) fn from確認済みの値(値: f64) -> Self {
        Self(値)
    }

    /// @contract 割合の実数値。0 より大きく 1 以下である。
    pub fn 値(&self) -> f64 {
        self.0
    }
}
