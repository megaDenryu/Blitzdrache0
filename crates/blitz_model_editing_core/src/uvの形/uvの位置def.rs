//! UVの位置: 面の角がテクスチャの画像のどの位置に当たるかを表す、有限の2成分。

use blitz_design::{MValueObject, M不変Data};

use super::{UVの位置の生成Error, UVの移動量};

/// UVの位置とは、面の角がテクスチャの画像のどの位置に当たるかを表す、有限の2成分 (u, v) のことである。v は上に向かって増える。
/// 0 から 1 の外も許し、作るときに丸めず、範囲へ収めない。どちらの成分も有限であることは、作るときに確かめる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UVの位置 {
    u: f32,
    v: f32,
}

impl M不変Data for UVの位置 {}
impl MValueObject for UVの位置 {}

impl UVの位置 {
    /// 2つの成分を確かめて、UV の位置を作る。どちらかが有限でなければ断る。値は変えない。
    pub fn try_from成分(u: f32, v: f32) -> Result<Self, UVの位置の生成Error> {
        if !u.is_finite() || !v.is_finite() {
            return Err(UVの位置の生成Error::有限でない成分 { u, v });
        }
        Ok(Self { u, v })
    }

    /// u の成分。
    pub fn u(&self) -> f32 {
        self.u
    }

    /// v の成分。
    pub fn v(&self) -> f32 {
        self.v
    }

    /// 移動量だけ動かした UV の位置を返す。動かした成分が有限でなければ断る。
    pub fn try_with動かした(&self, 移動量: UVの移動量) -> Result<Self, UVの位置の生成Error> {
        Self::try_from成分(self.u + 移動量.u(), self.v + 移動量.v())
    }
}
