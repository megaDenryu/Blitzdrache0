//! @explain 元の形の項目の値: 元の形の層の欄1つの値。長さか分割数である。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use crate::{元の形の分割数, 元の形の長さ, 元の形の項目, 元の形の項目の置き換えError};

/// @proof @contract 元の形の項目の値とは、元の形の層の欄1つの値のことであり、長さか分割数である。項目の今の値を見せるときと、欄で確定した新しい値を渡すときの両方に使う。
/// 新しい値は、まだ範囲を検査していない。置き換えるときに、項目の範囲(長さは0メートルより大きく10000メートル以下、分割数は項目ごとの下限以上64以下)で検査する。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 元の形の項目の値 {
    長さ(メートル),
    分割数(u32),
}

impl M不変Data for 元の形の項目の値 {}
impl MValueObject for 元の形の項目の値 {}

impl 元の形の項目の値 {
    // @contract @explain 長さの項目の値として、元の形の長さにする。分割数の値か、範囲の外の長さなら、項目を添えて断る。
    pub(crate) fn try_to長さ(self, 項目: 元の形の項目) -> Result<元の形の長さ, 元の形の項目の置き換えError> {
        match self {
            Self::長さ(長さ) => 元の形の長さ::try_fromメートル(長さ).map_err(|_| 元の形の項目の置き換えError::長さが範囲の外 { 項目, 長さ }),
            Self::分割数(_) => Err(元の形の項目の置き換えError::値の種類が違う { 項目 }),
        }
    }

    // @contract @explain 分割数の項目の値として、下限を持つ元の形の分割数にする。長さの値か、範囲の外の数なら、項目を添えて断る。
    pub(crate) fn try_to分割数<const 下限: u8>(self, 項目: 元の形の項目) -> Result<元の形の分割数<下限>, 元の形の項目の置き換えError> {
        match self {
            Self::分割数(数) => 元の形の分割数::try_from数(数).map_err(|_| 元の形の項目の置き換えError::分割数が範囲の外 { 項目, 数, 下限 }),
            Self::長さ(_) => Err(元の形の項目の置き換えError::値の種類が違う { 項目 }),
        }
    }
}
