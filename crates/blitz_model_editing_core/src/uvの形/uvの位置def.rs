//! @explain UVの位置: 面の角がテクスチャの画像のどの位置に当たるかを表す、有限の2成分。

use std::hash::{Hash, Hasher};

use blitz_design::{MValueObject, M不変Data};
use blitz_math::try_to単精度の無次元量;

use super::{UVの位置の生成Error, UVの移動量};

/// @explain @contract UVの位置とは、面の角がテクスチャの画像のどの位置に当たるかを表す、有限の2成分 (u, v) のことである。v は上に向かって増える。
/// 0 から 1 の外も許し、作るときに丸めず、範囲へ収めない。どちらの成分も有限であることを、作るときに確認する。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UVの位置 {
    u: f32,
    v: f32,
}

impl M不変Data for UVの位置 {}
impl MValueObject for UVの位置 {}

impl UVの位置 {
    /// @explain @contract 2つの成分が有限かを確認して、UV の位置を作る。どちらかが有限でなければ断る。値は変えない。
    pub fn try_from成分(u: f32, v: f32) -> Result<Self, UVの位置の生成Error> {
        if !u.is_finite() || !v.is_finite() {
            return Err(UVの位置の生成Error::有限でない成分 { u, v });
        }
        Ok(Self { u, v })
    }

    // @explain @contract 倍精度の2つの成分を単精度へ変換して、UV の位置を作る。どちらかが有限でないか、単精度に収まらなければ断る。途中の計算を倍精度で行う呼び出し側(投影・混ぜる引き継ぎ・位置での写し直し)が、倍精度から UV の位置へ変える入口はここだけである。
    pub(crate) fn try_from倍精度成分(u: f64, v: f64) -> Result<Self, UVの位置の生成Error> {
        let (Ok(単精度のu), Ok(単精度のv)) = (try_to単精度の無次元量(u), try_to単精度の無次元量(v)) else {
            return Err(UVの位置の生成Error::単精度に収まらない成分 { u, v });
        };
        Self::try_from成分(単精度のu, 単精度のv)
    }

    pub fn u(&self) -> f32 {
        self.u
    }

    pub fn v(&self) -> f32 {
        self.v
    }

    /// @explain 移動量だけ動かした UV の位置を返す。動かした成分が有限でなければ断る。
    pub fn try_with動かした(&self, 移動量: UVの移動量) -> Result<Self, UVの位置の生成Error> {
        Self::try_from成分(self.u + 移動量.u(), self.v + 移動量.v())
    }
}

// @explain 2つの成分はどちらも有限なので、`==` は同値関係であり、`Eq` を実装できる。同じ UV の位置どうしを集合の鍵にするために、`Hash` と合わせて持つ。
impl Eq for UVの位置 {}

impl Hash for UVの位置 {
    // @explain `0.0 == -0.0` なので、同じ位置は同じ値になるよう、零の符号を揃えてから(`+ 0.0` は `-0.0` を `0.0` にする)2進表現を読む。
    fn hash<H: Hasher>(&self, 状態: &mut H) {
        (self.u + 0.0).to_bits().hash(状態);
        (self.v + 0.0).to_bits().hash(状態);
    }
}
