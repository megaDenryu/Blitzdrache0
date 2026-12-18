//! @explain @contract @see 標本化周波数: 音の波形が1秒に持つ標本の数。受け取る範囲は 8000 以上 192000 以下である(判断3)。

use blitz_design::{MValueObject, M不変Data};

use crate::音の波形の生成Error;

const 下限: u32 = 8000;
const 上限: u32 = 192000;

/// @explain @contract 標本化周波数とは、音の波形が1秒に持つ標本の数のことである。8000以上192000以下の整数で表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 標本化周波数 {
    毎秒の標本の数: u32,
}

impl M不変Data for 標本化周波数 {}
impl MValueObject for 標本化周波数 {}

impl 標本化周波数 {
    /// @explain @contract 毎秒の標本の数から作る。8000以上192000以下でなければ断る。
    pub fn try_new(毎秒の標本の数: u32) -> Result<Self, 音の波形の生成Error> {
        if (下限..=上限).contains(&毎秒の標本の数) {
            Ok(Self { 毎秒の標本の数 })
        } else {
            Err(音の波形の生成Error::標本化周波数が範囲外 { 毎秒の標本の数, 下限, 上限 })
        }
    }

    pub fn 毎秒の標本の数(&self) -> u32 {
        self.毎秒の標本の数
    }
}
