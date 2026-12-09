//! 音の出口の形: 声のミキサーが書き込む先の、標本化周波数と、1組の標本に並ぶチャンネルの数(判断7)。
//! 出口のチャンネルの数は、波形と違って1か2に限らない(機器の既定の形が 5.1 チャンネルなどのことがある)。

use std::num::NonZeroU16;

use blitz_design::{MValueObject, M不変Data};

use crate::標本化周波数;

/// 音の出口の形とは、音の出口が1秒に受け取る標本の組の数と、1組に並ぶチャンネルの数の組のことである。チャンネルの数は1つ以上である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 音の出口の形 {
    標本化周波数: 標本化周波数,
    チャンネルの数: NonZeroU16,
}

impl M不変Data for 音の出口の形 {}
impl MValueObject for 音の出口の形 {}

impl 音の出口の形 {
    /// 標本化周波数と、1組に並ぶチャンネルの数から作る。
    pub fn new(標本化周波数: 標本化周波数, チャンネルの数: NonZeroU16) -> Self {
        Self { 標本化周波数, チャンネルの数 }
    }

    /// 出口が1秒に受け取る標本の組の数。
    pub fn 標本化周波数(&self) -> 標本化周波数 {
        self.標本化周波数
    }

    /// 1組に並ぶチャンネルの数。
    pub fn チャンネルの数(&self) -> NonZeroU16 {
        self.チャンネルの数
    }
}
