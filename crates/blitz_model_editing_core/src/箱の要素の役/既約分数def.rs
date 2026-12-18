//! @proof @explain 既約分数: 分子と分母が互いに素な、0以上1以下の分数。箱の中の位置を、分割数によらずに同じ値で表すために使う。

use std::cmp::Ordering;
use std::num::NonZeroU8;

use blitz_design::{MValueObject, M不変Data};

use crate::既約分数の生成Error;

/// @proof 既約分数とは、分母が1以上で、分子と分母が互いに素な、0以上1以下の分数のことである。同じ大きさの分数は、作り方によらず同じ分子と分母になる(2/4 は 1/2 になり、0 は 0/1、1 は 1/1 になる)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 既約分数 {
    分子: u8,
    分母: u8,
}

impl M不変Data for 既約分数 {}
impl MValueObject for 既約分数 {}

impl 既約分数 {
    pub const 値0: Self = Self { 分子: 0, 分母: 1 };

    pub const 値1: Self = Self { 分子: 1, 分母: 1 };

    /// @explain @contract 分子と分母から、約分した分数を作る。分母は0でないことを型が保証する。分子が分母を超えて分数が1を超えるなら拒む。
    pub fn try_from分子と分母(分子: u8, 分母: NonZeroU8) -> Result<Self, 既約分数の生成Error> {
        if 分子 > 分母.get() {
            return Err(既約分数の生成Error::分子が分母を超える { 分子, 分母: 分母.get() });
        }
        Ok(Self::from確認済みの分子と分母(分子, 分母))
    }

    // @explain @contract 約分して作る。前提: 分子が分母以下である。
    fn from確認済みの分子と分母(分子: u8, 分母: NonZeroU8) -> Self {
        let 約数 = calc最大公約数(分子, 分母.get());
        Self {
            分子: 分子 / 約数, 分母: 分母.get() / 約数
        }
    }

    /// @explain 約分した後の分子。
    pub fn 分子(&self) -> u8 {
        self.分子
    }

    /// @explain 約分した後の分母。1以上である。
    pub fn 分母(&self) -> u8 {
        self.分母
    }

    // @explain 他の分数との和が1より小さいか。面取りの角の網の位置(2つの分数の和が1より小さい)の確認が使う。
    pub(crate) fn 和が1未満か(&self, 他: Self) -> bool {
        u32::from(self.分子) * u32::from(他.分母) + u32::from(他.分子) * u32::from(self.分母) < u32::from(self.分母) * u32::from(他.分母)
    }

    /// @explain 0から1の分数を、中心を0とする -0.5 から 0.5 の実数へ変える。1/2 を挟んで対称な分数(1/4 と 3/4)は、符号だけが違う実数になる。
    pub fn to原点中心の実数(&self) -> f32 {
        f32::from(i16::from(self.分子) * 2 - i16::from(self.分母)) / f32::from(u16::from(self.分母) * 2)
    }
}

impl PartialOrd for 既約分数 {
    fn partial_cmp(&self, 他: &Self) -> Option<Ordering> {
        Some(self.cmp(他))
    }
}

/// @explain @contract 分数の大きさの順に並べる。約分してあるので、大きさが等しいことと `Eq` で等しいことは同じである。
impl Ord for 既約分数 {
    fn cmp(&self, 他: &Self) -> Ordering {
        (u16::from(self.分子) * u16::from(他.分母)).cmp(&(u16::from(他.分子) * u16::from(self.分母)))
    }
}

// @explain @contract ユークリッドの互除法。前提: どちらかが0でない(0と分母の最大公約数は分母である)。
fn calc最大公約数(mut 一方: u8, mut 他方: u8) -> u8 {
    while 他方 != 0 {
        (一方, 他方) = (他方, 一方 % 他方);
    }
    一方
}
