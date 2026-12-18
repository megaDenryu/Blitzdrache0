//! @explain UVの移動量: UV の位置を動かす量。有限の2成分。

use blitz_design::{MValueObject, M不変Data};

use super::UVの移動量の生成Error;

/// @explain UVの移動量とは、UV の位置を動かす量を表す、有限の2成分 (u, v) のことである。UV の位置とは別の型であり、位置と量の取り違えを型が止める。画面の画素の位置は、画面のクレートの型である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UVの移動量 {
    u: f32,
    v: f32,
}

impl M不変Data for UVの移動量 {}
impl MValueObject for UVの移動量 {}

impl UVの移動量 {
    /// @explain 2つの成分が有限かを確認して、UV の移動量を作る。どちらかが有限でなければ断る。値は変えない。
    pub fn try_from成分(u: f32, v: f32) -> Result<Self, UVの移動量の生成Error> {
        if !u.is_finite() || !v.is_finite() {
            return Err(UVの移動量の生成Error::有限でない成分 { u, v });
        }
        Ok(Self { u, v })
    }

    pub fn u(&self) -> f32 {
        self.u
    }

    pub fn v(&self) -> f32 {
        self.v
    }

    /// @explain 動かさない量か。2つの成分がどちらも 0 なら真である。
    pub fn 零か(&self) -> bool {
        self.u == 0.0 && self.v == 0.0
    }
}
