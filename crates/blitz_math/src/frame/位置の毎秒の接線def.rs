//! @purpose 位置の毎秒の接線。位置の3成分(メートル)の1秒あたりの変化率を、補間の式が区間ごとに受け取れる形で持つ。
//!
//! 位置と同じく空間の幻影型を持つのは、骨の局所の位置の接線を別の空間の位置へ使う取り違えを型で止めるためである。
//! 並進の速度(`速度`)と別の型にするのは、速度が物理の状態であり、この型が補間の式へ渡す動きの曲線の傾きだからである。

use std::fmt;
use std::marker::PhantomData;

use glam::Vec3;

use super::space::空間;
use super::三成分の接線の生成error::三成分の接線の生成Error;

/// @contract 位置の3成分(メートル)の1秒あたりの変化率。
/// 不変条件: 3成分がすべて有限である。
#[repr(transparent)]
pub struct 位置の毎秒の接線<空間種> {
    内部: Vec3,
    _空間: PhantomData<空間種>,
}

impl<空間種: 空間> 位置の毎秒の接線<空間種> {
    /// @contract x・y・z の順の配列から作る。非有限の成分を型付きエラーで拒む。
    pub fn try_from_xyz配列(成分: [f32; 3]) -> Result<Self, 三成分の接線の生成Error> {
        if let Some(添字) = 成分.iter().position(|値| !値.is_finite()) {
            return Err(三成分の接線の生成Error::非有限成分 { 添字 });
        }
        Ok(Self {
            内部: Vec3::from_array(成分),
            _空間: PhantomData,
        })
    }

    /// @explain 変化しない接線。動きを止めるときと、一定の区間に使う。
    pub fn zero() -> Self {
        Self { 内部: Vec3::ZERO, _空間: PhantomData }
    }

    /// @contract 境界向けの生値出口: x・y・zの順に並べた3成分。書き出した形を実行用の形へ写す処理が使う。
    pub fn 境界用xyz配列(&self) -> [f32; 3] {
        self.内部.to_array()
    }

    pub(super) fn 内部ベクトル(&self) -> Vec3 {
        self.内部
    }
}

// @purpose 手動実装する理由: 幻影型パラメータにClone/Copy/PartialEq境界を要求しないため。
impl<空間種> Clone for 位置の毎秒の接線<空間種> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<空間種> Copy for 位置の毎秒の接線<空間種> {}

impl<空間種> PartialEq for 位置の毎秒の接線<空間種> {
    fn eq(&self, 相手: &Self) -> bool {
        self.内部 == 相手.内部
    }
}

impl<空間種> fmt::Debug for 位置の毎秒の接線<空間種> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("位置の毎秒の接線").field("内部", &self.内部).finish()
    }
}
