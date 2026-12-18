//! @explain @contract @see チャンネルの数: 音の波形が持つ音声信号の系統数。受け取るのはモノラルとステレオだけである(判断3)。

use blitz_design::{MValueObject, M不変Data};

use crate::音の波形の生成Error;

/// @explain @contract チャンネルの数とは、音の波形が持つ音声信号の系統数のことである。1系統のモノラルか、左右2系統のステレオに限る。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum チャンネルの数 {
    モノラル,
    ステレオ,
}

impl M不変Data for チャンネルの数 {}
impl MValueObject for チャンネルの数 {}

impl チャンネルの数 {
    /// @explain @contract 数から作る。1か2でなければエラーを返す。
    pub fn try_from数(数: u16) -> Result<Self, 音の波形の生成Error> {
        match 数 {
            1 => Ok(Self::モノラル),
            2 => Ok(Self::ステレオ),
            _ => Err(音の波形の生成Error::チャンネルの数が1でも2でもない { 数 }),
        }
    }

    /// @explain 数値(1または2)で表したチャンネルの数。
    pub fn 数(&self) -> u16 {
        match self {
            Self::モノラル => 1,
            Self::ステレオ => 2,
        }
    }
}
