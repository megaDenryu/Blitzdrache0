//! @explain @see 格子のフレームレート: アニメーションクリップが持つ、キーフレームを置く格子と目盛りのための1秒あたりのフレーム数。評価にも、キーフレームの時刻の確認にも使わない。時刻を格子に合わせるのは画面である。
//! 参照: `_doc/設計/アニメーションの実装の設計.md` の判断4。

use std::num::NonZeroU32;

use blitz_design::{MValueObject, M不変Data};

use super::格子のフレームレートの生成Error;

const 既定の毎秒のフレーム数: NonZeroU32 = match NonZeroU32::new(30) {
    Some(フレーム数) => フレーム数,
    None => panic!("30は0でない"),
};

/// @explain @contract 格子のフレームレートとは、アニメーションクリップが持つ、キーフレームを置く格子と目盛りのための、0より大きい整数の1秒あたりのフレーム数のことである。既定(`Default`)は30である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 格子のフレームレート(NonZeroU32);

impl M不変Data for 格子のフレームレート {}
impl MValueObject for 格子のフレームレート {}

impl Default for 格子のフレームレート {
    fn default() -> Self {
        Self(既定の毎秒のフレーム数)
    }
}

impl 格子のフレームレート {
    /// @explain 1秒あたりのフレーム数から作る。0なら断る。
    pub fn try_from毎秒のフレーム数(毎秒のフレーム数: u32) -> Result<Self, 格子のフレームレートの生成Error> {
        NonZeroU32::new(毎秒のフレーム数).map(Self).ok_or(格子のフレームレートの生成Error::フレーム数が0である)
    }

    pub const fn 毎秒のフレーム数(self) -> u32 {
        self.0.get()
    }

    /// @explain 0でないことを型で表した、1秒あたりのフレーム数。層4の時間軸の刻みを作る画面が、0でないという条件を書き写さずに受け取るために公開する。
    pub const fn 非零の毎秒のフレーム数(self) -> NonZeroU32 {
        self.0
    }
}
