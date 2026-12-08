//! 空間に属する3次元位置。

use std::fmt;
use std::marker::PhantomData;

use glam::Vec3;

use super::space::空間;
use crate::units::{メートル, 単位の量の生成Error};

/// 型パラメータ`空間`が属する座標系を表す位置。異なる空間どうしの位置は
/// 直接演算できず、`変換`を介してのみ写像できる。
#[repr(transparent)]
pub struct 位置<空間種> {
    内部: Vec3,
    _空間: PhantomData<空間種>,
}

impl<空間種: 空間> 位置<空間種> {
    /// x・y・z成分（メートル）から位置を生成する。
    pub fn new(x: メートル, y: メートル, z: メートル) -> Self {
        Self {
            内部: Vec3::new(x.値(), y.値(), z.値()),
            _空間: PhantomData,
        }
    }

    /// x・y・zの順に並べたメートルの成分から位置を作る。外から読んだ成分(ファイル・外部のライブラリ)を受け入れるときに使い、非有限の成分を拒む。
    pub fn try_from_xyz配列(成分: [f32; 3]) -> Result<Self, 単位の量の生成Error> {
        let [x, y, z] = 成分;
        Ok(Self::new(メートル::try_new(x)?, メートル::try_new(y)?, メートル::try_new(z)?))
    }

    /// 空間の原点。どの成分も0メートルである。
    pub fn zero() -> Self {
        Self::from内部(Vec3::ZERO)
    }

    /// x・y・zの順のメートルの成分。実行時形式への書き出しと外部へ渡す境界で使う。
    pub fn 境界用xyz配列(&self) -> [f32; 3] {
        self.内部.to_array()
    }

    pub fn x(&self) -> メートル {
        メートル::from検査なしの値(self.内部.x)
    }

    pub fn y(&self) -> メートル {
        メートル::from検査なしの値(self.内部.y)
    }

    pub fn z(&self) -> メートル {
        メートル::from検査なしの値(self.内部.z)
    }

    /// 3つの成分がどれも有限か。`位置::new` と `メートル` の演算は成分を検査しないため、有限を約束する型の生成ではこれで確認する。
    pub fn 有限か(&self) -> bool {
        self.内部.is_finite()
    }

    pub(crate) fn 内部ベクトル(&self) -> Vec3 {
        self.内部
    }

    pub(crate) fn from内部(内部: Vec3) -> Self {
        Self { 内部, _空間: PhantomData }
    }
}

// 手動実装する理由: deriveは型パラメータ`空間種`自身にもClone/Copy/Debugを
// 要求してしまうが、空間種は実行時表現を持たない幻影型のため境界は不要。
impl<空間種> Clone for 位置<空間種> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<空間種> Copy for 位置<空間種> {}

impl<空間種> PartialEq for 位置<空間種> {
    fn eq(&self, other: &Self) -> bool {
        self.内部 == other.内部
    }
}

impl<空間種> fmt::Debug for 位置<空間種> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("位置").field("内部", &self.内部).finish()
    }
}
