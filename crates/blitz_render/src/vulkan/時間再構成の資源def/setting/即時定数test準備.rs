//! `shaders/temporal_reconstruction_setting.slang`の即時定数の構造体と、それを読む2つの関数(深度から奥行きを戻す・同じ面と認める)の写し。
//! シェーダーを試験で走らせられないため、即時定数の並びの試験がこの写しにバイト列を読ませる。
//! 注意: 写しの式がシェーダーと食い違うと、試験は通っても絵が違う。シェーダーを直すときはこの写しも同じに直す。

#![allow(clippy::unwrap_used)]

use crate::vulkan::映し方のシェーダーの番号def::映し方のシェーダーの番号;
use crate::映し方と描き方def::映し方Kind;

/// `TemporalReconstructionSetting`の写し。シェーダーが読むのと同じ位置から読む。
pub(super) struct シェーダーが読む即時定数 {
    pub(super) 近クリップ: f32,
    pub(super) 遠クリップ: f32,
    pub(super) 今のフレームの寄与率: f32,
    pub(super) 出現領域の割合: f32,
    pub(super) 寸法: [u32; 2],
    pub(super) 履歴が有効か: u32,
    pub(super) 映し方の番号: u32,
    pub(super) 出現領域の長さ: f32,
}

impl シェーダーが読む即時定数 {
    pub(super) fn fromバイト列(バイト列: &[u8]) -> Self {
        let 単精度 = |位置: usize| f32::from_le_bytes(バイト列[位置..位置 + 4].try_into().unwrap());
        let 整数 = |位置: usize| u32::from_le_bytes(バイト列[位置..位置 + 4].try_into().unwrap());
        Self {
            近クリップ: 単精度(0),
            遠クリップ: 単精度(4),
            今のフレームの寄与率: 単精度(8),
            出現領域の割合: 単精度(12),
            寸法: [整数(16), 整数(20)],
            履歴が有効か: 整数(24),
            映し方の番号: 整数(28),
            出現領域の長さ: 単精度(32),
        }
    }

    /// `temporalViewDepthOfDepth`の写し。
    pub(super) fn 奥行きを戻す(&self, 深度: f32) -> f32 {
        let (近, 遠) = (self.近クリップ, self.遠クリップ);
        if self.映し方の番号 == 映し方のシェーダーの番号(映し方Kind::平行投影) {
            return 遠 - 深度 * (遠 - 近);
        }
        遠 * 近 / (近 + 深度 * (遠 - 近))
    }

    /// `temporalSameSurface`の写し。映し方の番号を見ない。
    pub(super) fn 同じ面か(&self, 前の奥行き: f32, 今の奥行き: f32) -> bool {
        (前の奥行き - 今の奥行き).abs() <= self.出現領域の割合 * 今の奥行き + self.出現領域の長さ
    }
}
