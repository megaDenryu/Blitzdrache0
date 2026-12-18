//! @explain @purpose 毎秒の接線。回転の4成分(x・y・z・w)の1秒あたりの変化率を、補間の式が区間ごとに受け取れる形で持つ。
//!
//! クォータニオンと同じく入力空間と出力空間の幻影型を持つのは、骨の局所の回転の接線を、別の空間の回転へ使う取り違えを型で止めるためである。
//! 成分は回転の長さを保たない変化率であり、回転そのものではないため、`クォータニオン`とは別の型にする。

use std::fmt;
use std::marker::PhantomData;
use std::ops::Neg;

use glam::Vec4;

use super::space::空間;
use super::毎秒の接線の生成error::毎秒の接線の生成Error;

/// @contract 回転の4成分の1秒あたりの変化率。
/// 不変条件: 4成分がすべて有限である。
#[repr(transparent)]
pub struct 毎秒の接線<入力空間, 出力空間> {
    内部: Vec4,
    _入力: PhantomData<入力空間>,
    _出力: PhantomData<出力空間>,
}

impl<入力空間, 出力空間> 毎秒の接線<入力空間, 出力空間> {
    pub(super) fn from内部(内部: Vec4) -> Self {
        Self {
            内部, _入力: PhantomData, _出力: PhantomData
        }
    }

    pub(super) fn 内部ベクトル(&self) -> Vec4 {
        self.内部
    }
}

impl<入力空間: 空間, 出力空間: 空間> 毎秒の接線<入力空間, 出力空間> {
    /// @explain x・y・z・w の順の配列から作る。非有限の成分を型付きエラーで拒む。
    pub fn try_from_xyzw配列(成分: [f32; 4]) -> Result<Self, 毎秒の接線の生成Error> {
        let [x, y, z, w] = 成分;
        if ![x, y, z, w].iter().all(|値| 値.is_finite()) {
            return Err(毎秒の接線の生成Error::非有限成分 { x, y, z, w });
        }
        Ok(Self::from内部(Vec4::from_array(成分)))
    }

    /// @purpose 変化しない接線。回転の端で動きを止めるときと、一定の区間に使う。
    pub fn zero() -> Self {
        Self::from内部(Vec4::ZERO)
    }

    /// @purpose 境界向けの生値出口: x・y・z・wの順に並べた4成分。書き出した形を実行用の形へ写す処理が使う。
    pub fn 境界用xyzw配列(&self) -> [f32; 4] {
        self.内部.to_array()
    }
}

/// @purpose 符号を反転した接線。回転の符号を反転した(同じ回転を表す別の側へ移した)ときに、接線も同じ側へ移すために使う。
impl<入力空間, 出力空間> Neg for 毎秒の接線<入力空間, 出力空間> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::from内部(-self.内部)
    }
}

// @purpose 手動実装する理由: 幻影型パラメータにClone/Copy/PartialEq境界を要求しないため。
impl<入力空間, 出力空間> Clone for 毎秒の接線<入力空間, 出力空間> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<入力空間, 出力空間> Copy for 毎秒の接線<入力空間, 出力空間> {}

impl<入力空間, 出力空間> PartialEq for 毎秒の接線<入力空間, 出力空間> {
    fn eq(&self, other: &Self) -> bool {
        self.内部 == other.内部
    }
}

impl<入力空間, 出力空間> fmt::Debug for 毎秒の接線<入力空間, 出力空間> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("毎秒の接線").field("内部", &self.内部).finish()
    }
}
