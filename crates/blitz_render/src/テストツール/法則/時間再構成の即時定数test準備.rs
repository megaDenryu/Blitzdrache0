//! `shaders/temporal_reconstruction_setting.slang`の即時定数の構造体と、それを読む2つの関数(深度から奥行きを戻す・同じ面と認める)の写し。
//! シェーダーを回帰テストで走らせられないため、即時定数の並びの回帰テストがこの写しにバイト列を読ませる。
//! 注意: 写しの式がシェーダーと食い違うと、回帰テストは通っても絵が違う。シェーダーを直すときはこの写しも同じに直す。
//! 参照: `crate::vulkan::時間再構成の資源def::setting`

#![allow(clippy::unwrap_used)]

use ash::vk;
use blitz_math::{メートル, ラジアン, 平行投影の量, 画素内ずらし, 透視投影の量};

use crate::vulkan::映し方のシェーダーの番号def::映し方のシェーダーの番号;
use crate::vulkan::時間再構成の資源def::setting::即時定数を組み立てる;
use crate::映し方と描き方def::映し方Kind;
use crate::時間再構成::{時間再構成が読む射影の量, 時間再構成の描画設定, 時間再構成方式};

pub(crate) const 相対許容: f32 = 0.05;
pub(crate) const 寸法: vk::Extent2D = vk::Extent2D { width: 1280, height: 720 };

pub(crate) fn ずらし() -> 画素内ずらし {
    画素内ずらし::try_from画素(0.25, -0.25, 1280, 720).unwrap()
}

pub(crate) fn 透視投影() -> 透視投影の量 {
    透視投影の量::try_new(メートル::new(0.25), メートル::new(400.0), ラジアン::度から(60.0), 16.0 / 9.0, ずらし()).unwrap()
}

pub(crate) fn 平行投影(縦の長さ: f32) -> 平行投影の量 {
    平行投影の量::try_new(メートル::new(縦の長さ), 16.0 / 9.0, メートル::new(1.0), メートル::new(800.0), ずらし()).unwrap()
}

pub(crate) fn 設定() -> 時間再構成の描画設定 {
    時間再構成の描画設定 {
        方式: 時間再構成方式::履歴混合,
        今のフレームの寄与率: 0.1,
        出現領域の相対許容: 相対許容,
    }
}

pub(crate) fn 即時定数をシェーダーの写しで読む(射影: impl Into<時間再構成が読む射影の量>) -> (Vec<u8>, シェーダーが読む即時定数) {
    let バイト列 = 即時定数を組み立てる(射影.into(), 寸法, 設定(), true);
    let 読んだもの = シェーダーが読む即時定数::fromバイト列(&バイト列);
    (バイト列, 読んだもの)
}

/// `TemporalReconstructionSetting`の写し。シェーダーが読むのと同じ位置から読む。
pub(crate) struct シェーダーが読む即時定数 {
    pub(crate) 近クリップ: f32,
    pub(crate) 遠クリップ: f32,
    pub(crate) 今のフレームの寄与率: f32,
    pub(crate) 出現領域の割合: f32,
    pub(crate) 寸法: [u32; 2],
    pub(crate) 履歴が有効か: u32,
    pub(crate) 映し方の番号: u32,
    pub(crate) 出現領域の長さ: f32,
}

impl シェーダーが読む即時定数 {
    pub(crate) fn fromバイト列(バイト列: &[u8]) -> Self {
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
    pub(crate) fn 奥行きを戻す(&self, 深度: f32) -> f32 {
        let (近, 遠) = (self.近クリップ, self.遠クリップ);
        if self.映し方の番号 == 映し方のシェーダーの番号(映し方Kind::平行投影) {
            return 遠 - 深度 * (遠 - 近);
        }
        遠 * 近 / (近 + 深度 * (遠 - 近))
    }

    /// `temporalSameSurface`の写し。映し方の番号を見ない。
    pub(crate) fn 同じ面か(&self, 前の奥行き: f32, 今の奥行き: f32) -> bool {
        (前の奥行き - 今の奥行き).abs() <= self.出現領域の割合 * 今の奥行き + self.出現領域の長さ
    }
}
