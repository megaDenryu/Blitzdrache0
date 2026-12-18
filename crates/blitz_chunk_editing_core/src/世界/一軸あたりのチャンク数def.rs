//! @explain 世界の区画割りが東西と南北のそれぞれに並べるチャンクの数。

use blitz_design::{MValueObject, M不変Data};

use crate::世界の区画割りの生成Error;

/// @explain @contract 一軸あたりのチャンク数とは、世界の区画割りが東西と南北のそれぞれに並べるチャンクの数のことであり、1以上である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 一軸あたりのチャンク数(u16);

impl M不変Data for 一軸あたりのチャンク数 {}
impl MValueObject for 一軸あたりのチャンク数 {}

impl 一軸あたりのチャンク数 {
    /// @explain @contract 数が1以上であることを検査して作る。
    pub fn try_new(数: u16) -> Result<Self, 世界の区画割りの生成Error> {
        if 数 == 0 {
            return Err(世界の区画割りの生成Error::チャンク数が0);
        }
        Ok(Self(数))
    }

    /// @explain @purpose チャンクの数。保存の形へ書く境界で使う。
    pub fn 数(&self) -> u16 {
        self.0
    }
}
