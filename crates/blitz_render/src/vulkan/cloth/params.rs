//! @explain @coupled @external @rejected 布シミュレーションの定数バッファ(ClothParams、96バイト)のバイト列化。レイアウトは
//! shaders/cloth_step.slang冒頭の仕様と一致させる(std140。全メンバがvec4/uint4のため詰め物なし)。
//! 離す介入の復元値だった既定逆質量は持たない。固定と掴みは目標拘束であり、粒子の逆質量は物性のまま変わらない(判断6)。

use std::sync::Arc;

use crate::vulkan::frame::布の工程の規模;
use crate::フレーム描画入力def::布フレーム入力;
use crate::布素材def::布定数;

pub(super) const バイト長: usize = 96;
pub(super) const 介入上限件数: u32 = 64;

pub(super) struct 固定部 {
    pub(super) 定数: 布定数,
    pub(super) 一辺粒子数: u32,
    pub(super) 規模: Arc<布の工程の規模>, // 工程を積む本数とスレッド数。毎フレームの描画入力は同じ実体を`Arc`で共有して読む
}

pub(super) fn toバイト列(固定: &固定部, 入力: &布フレーム入力) -> Vec<u8> {
    let mut バイト列 = Vec::with_capacity(バイト長);
    // @explain gravityDt
    f32列を積む(&mut バイト列, &[固定.定数.重力[0], 固定.定数.重力[1], 固定.定数.重力[2], 固定.定数.刻み幅.秒().値()]);
    // @explain gridOrigin + セル寸法(=粒子間隔)
    f32列を積む(&mut バイト列, &[固定.定数.グリッド原点[0], 固定.定数.グリッド原点[1], 固定.定数.グリッド原点[2], 固定.定数.粒子間隔]);
    // @explain capsuleA + 半径
    f32列を積む(&mut バイト列, &[入力.第1のカプセル端点[0], 入力.第1のカプセル端点[1], 入力.第1のカプセル端点[2], 入力.カプセル半径]);
    // @explain capsuleB + 予備
    f32列を積む(&mut バイト列, &[入力.第2のカプセル端点[0], 入力.第2のカプセル端点[1], 入力.第2のカプセル端点[2], 0.0]);
    // @explain counts { 粒子数, 一辺, 介入件数, 目標拘束の数 }
    for 値 in [固定.規模.粒子数(), 固定.一辺粒子数, 入力.介入件数, 固定.規模.目標拘束の数()] {
        バイト列.extend_from_slice(&値.to_le_bytes());
    }
    // @explain misc { 衝突半径(粒子間隔の0.4倍), 刻み幅の2乗の逆数, 速度減衰, 予備 }
    f32列を積む(&mut バイト列, &[固定.定数.粒子間隔 * 0.4, 固定.定数.刻み幅.刻み幅の2乗の逆数(), 固定.定数.速度減衰, 0.0]);
    バイト列
}

fn f32列を積む(バイト列: &mut Vec<u8>, 値list: &[f32]) {
    for 値 in 値list {
        バイト列.extend_from_slice(&値.to_le_bytes());
    }
}
