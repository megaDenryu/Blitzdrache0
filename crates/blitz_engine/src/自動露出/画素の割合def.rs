//! @explain @contract 全体に対する画素の割合。0以上1以下の比であり、0から100の百分率と型で区別する。

use super::{画素件数, 自動露出の計算Error};

/// @contract 不変条件: 有限かつ0以上1以下である。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct 画素の割合(f32);

impl 画素の割合 {
    pub fn try_new(値: f32) -> Result<Self, 自動露出の計算Error> {
        if !値.is_finite() || !(0.0..=1.0).contains(&値) {
            return Err(自動露出の計算Error::値域外("画素の割合", 値));
        }
        Ok(Self(値))
    }

    /// @explain @purpose 部分の件数を全体の件数で割る。全体が0件のときは割合が定まらないため、0を返さず型付きの失敗にする。
    pub fn try_from件数の比(部分: 画素件数, 全体: 画素件数) -> Result<Self, 自動露出の計算Error> {
        if 全体.値() == 0 {
            return Err(自動露出の計算Error::割合の分母が零件);
        }
        Self::try_new(部分.実数で表す() / 全体.実数で表す())
    }

    pub fn 値(&self) -> f32 {
        self.0
    }

    pub fn 百分率(&self) -> f32 {
        self.0 * 100.0
    }
}
