//! @purpose 縦横比。映す範囲の横の長さを縦の長さで割った比を、有限かつ正の値として持つ。
//!
//! 値の型にするのは、平行投影の量と透視投影の量が別々に検査していた値域を1か所へ寄せ、
//! 読み出す側が値域の保証された型を受け取れるようにするためである。値域を外れた値は、この型の生成時にエラーとして弾かれる。

use std::num::NonZeroU16;

use super::射影の量の値域の検査::check有限かつ正;
use super::射影の量の生成error::射影の量の生成Error;

/// @contract 映す範囲の横の長さを縦の長さで割った比。
/// 不変条件: 有限かつ正である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 縦横比 {
    値: f32,
}

impl 縦横比 {
    pub fn try_new(値: f32) -> Result<Self, 射影の量の生成Error> {
        check有限かつ正("縦横比", 値)?;
        Ok(Self { 値 })
    }

    /// @explain 画素の幅と高さの比(幅/高さ)から作る。0でない整数どうしの比は、有限かつ正であることが型から決まるため、失敗しない。
    pub fn from幅と高さ(幅: NonZeroU16, 高さ: NonZeroU16) -> Self {
        Self {
            値: f32::from(幅.get()) / f32::from(高さ.get()),
        }
    }

    pub fn 値(self) -> f32 {
        self.値
    }
}
