//! 箱の分割数: 箱の1つの軸を分ける数。1以上64以下である。範囲を検査して作る。

use std::num::NonZeroU8;

use blitz_design::{MValueObject, M不変Data};

use crate::箱の分割数の生成Error;

const 分割数の上限: u8 = 64;

/// 箱の分割数とは、箱の1つの軸を等分する数のことである。1以上64以下であり、作るときに範囲を検査する。
/// 上限は、頂点と面の数を抑えるために置く。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 箱の分割数(NonZeroU8);

impl M不変Data for 箱の分割数 {}
impl MValueObject for 箱の分割数 {}

impl 箱の分割数 {
    /// 最小の分割数。分けない(1)。
    pub const 最小: Self = Self(NonZeroU8::MIN);

    /// 数が1以上64以下であることを検査して、箱の分割数を作る。
    pub fn try_from数(数: u32) -> Result<Self, 箱の分割数の生成Error> {
        let 範囲内の数 = u8::try_from(数).ok().filter(|値| *値 <= 分割数の上限);
        範囲内の数.and_then(NonZeroU8::new).map(Self).ok_or(箱の分割数の生成Error::範囲の外 { 数 })
    }

    /// 分割する数。1以上64以下である。
    pub fn 数(&self) -> u8 {
        self.0.get()
    }

    // 分割した軸の目盛りの比の分母にする、0でない数。
    pub(crate) fn to分母(&self) -> NonZeroU8 {
        self.0
    }
}
