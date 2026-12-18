//! @explain @purpose 空間に属する面積ベクトル。2つの変位の外積であり、長さは平行四辺形の面積(平方メートル)、向きはその面の法線である。
//! 変位と別の型にするのは、外積の単位がメートルの2乗であり、メートルの変位と足しても意味が定まらないためである。
//! 曲げ拘束が三角形の法線と面積を読み、線の曲げが2つの線分の張る面の法線を読む入口である。

use std::fmt;
use std::marker::PhantomData;
use std::ops::Add;

use glam::Vec3;

use super::direction::方向;
use super::space::空間;
use super::方向の生成error::方向の生成Error;
use crate::units::平方メートル;

#[repr(transparent)]
pub struct 面積ベクトル<空間種> {
    内部: Vec3,
    _空間: PhantomData<空間種>,
}

impl<空間種: 空間> 面積ベクトル<空間種> {
    /// @explain 平行四辺形の面積。三角形の面積はこの半分である。
    pub fn 長さ(&self) -> 平方メートル {
        平方メートル::from検査なしの値(self.内部.length())
    }

    /// @explain @contract 面の単位法線。長さが0の面積ベクトル(潰れた三角形)は正規化で非有限になるため型付きエラーで拒む。
    pub fn try_calc単位方向(&self) -> Result<方向<空間種>, 方向の生成Error> {
        let 正規化 = self.内部 / self.内部.length();
        方向::try_new(正規化.x, 正規化.y, 正規化.z)
    }

    pub(crate) fn from内部(内部: Vec3) -> Self {
        Self { 内部, _空間: PhantomData }
    }
}

/// @explain 面積ベクトルどうしの和。同じ平面に張る面積ベクトルを足すと符号付きの面積の和になり、多角形の面積ベクトルを三角形の面積ベクトルの和として求められる。
impl<空間種: 空間> Add for 面積ベクトル<空間種> {
    type Output = Self;

    fn add(self, 右辺: Self) -> Self {
        Self::from内部(self.内部 + 右辺.内部)
    }
}

// @purpose 手動実装: deriveはファントム型パラメータ自身にも境界を要求するが、空間種は実行時表現を持たない。
impl<空間種> Clone for 面積ベクトル<空間種> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<空間種> Copy for 面積ベクトル<空間種> {}

impl<空間種> PartialEq for 面積ベクトル<空間種> {
    fn eq(&self, 相手: &Self) -> bool {
        self.内部 == 相手.内部
    }
}

impl<空間種> fmt::Debug for 面積ベクトル<空間種> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("面積ベクトル").field("内部", &self.内部).finish()
    }
}
