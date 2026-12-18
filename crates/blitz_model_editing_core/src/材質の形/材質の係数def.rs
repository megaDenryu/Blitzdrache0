//! @explain @contract 材質の係数: 材質の粗さと金属度に使う、0以上1以下の有限値。

use blitz_design::{MValueObject, M不変Data};

use super::材質の係数の生成Error;

/// @explain @contract 材質の係数とは、材質の粗さと金属度に使う、0以上1以下の有限値のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 材質の係数(f32);

impl M不変Data for 材質の係数 {}
impl MValueObject for 材質の係数 {}

impl 材質の係数 {
    /// @contract 値が 0 以上 1 以下の有限値か確認して作る。条件を満たさなければ断る。
    pub fn try_from値(値: f32) -> Result<Self, 材質の係数の生成Error> {
        if !(0.0..=1.0).contains(&値) {
            return Err(材質の係数の生成Error::値が範囲の外 { 値 });
        }
        Ok(Self(値))
    }

    pub fn 値(&self) -> f32 {
        self.0
    }
}
