//! 横縦比。映す範囲の横の長さを縦の長さで割った比を、有限かつ正の値として持つ。
//!
//! 値の型にするのは、平行投影の量と透視投影の量が別々に確かめていた値域を1か所へ寄せ、
//! 読み出す側が値域を知っている型を受け取るためである。値域を外れた値は、この型を作る口が拒む。

use super::射影の量の値域の検査::check有限かつ正;
use super::射影の量の生成errordef::射影の量の生成Error;

/// 映す範囲の横の長さを縦の長さで割った比。
/// 不変条件: 有限かつ正である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 横縦比 {
    値: f32,
}

impl 横縦比 {
    pub fn try_new(値: f32) -> Result<Self, 射影の量の生成Error> {
        check有限かつ正("横縦比", 値)?;
        Ok(Self { 値 })
    }

    pub fn 値(self) -> f32 {
        self.値
    }
}
