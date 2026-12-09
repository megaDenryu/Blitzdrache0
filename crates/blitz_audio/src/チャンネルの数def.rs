//! チャンネルの数: 音の波形が持つ音の通り道の数。受け取るのはモノラルとステレオだけである(判断3)。

use blitz_design::{MValueObject, M不変Data};

use crate::音の波形の作成Error;

/// チャンネルの数とは、音の波形が持つ音の通り道の数のことである。1つのモノラルか2つのステレオに限る。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum チャンネルの数 {
    /// 通り道が1つ。
    モノラル,
    /// 通り道が左右の2つ。
    ステレオ,
}

impl M不変Data for チャンネルの数 {}
impl MValueObject for チャンネルの数 {}

impl チャンネルの数 {
    /// 数から作る。1か2でなければ断る。
    pub fn try_from数(数: u16) -> Result<Self, 音の波形の作成Error> {
        match 数 {
            1 => Ok(Self::モノラル),
            2 => Ok(Self::ステレオ),
            _ => Err(音の波形の作成Error::チャンネルの数が1でも2でもない { 数 }),
        }
    }

    /// 通り道の数。
    pub fn 数(&self) -> u16 {
        match self {
            Self::モノラル => 1,
            Self::ステレオ => 2,
        }
    }
}
