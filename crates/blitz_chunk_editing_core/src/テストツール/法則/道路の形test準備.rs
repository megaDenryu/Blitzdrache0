//! @purpose 道路の形の計算の回帰テストが共通に使う、数の組から道路の値を作る準備。
#![allow(clippy::unwrap_used)]

use blitz_math::メートル;

use crate::道路の形の計算::{散布除外バッファ, 道路の全幅, 道路の制御点, 道路の曲線, 道路の細分割数};

// @explain (東, 高さ, 南) の組listを通る曲線。成分の順はブラウザ版の (x, y, z) と同じである。
pub(super) fn 東と高さと南の組listを通る曲線(点list: &[(f32, f32, f32)]) -> 道路の曲線 {
    let 制御点: Vec<道路の制御点> = 点list.iter().map(|&(東, 高さ, 南)| 道路の制御点::try_new(メートル::new(東), メートル::new(南), メートル::new(高さ)).unwrap()).collect();
    道路の曲線::from制御点の列(&制御点).unwrap()
}

pub(super) fn 道路の全幅を作る(長さ: f32) -> 道路の全幅 {
    道路の全幅::try_new(メートル::new(長さ)).unwrap()
}

pub(super) fn 散布除外バッファを作る(長さ: f32) -> 散布除外バッファ {
    散布除外バッファ::try_new(メートル::new(長さ)).unwrap()
}

pub(super) fn 道路の細分割数を作る(数: u16) -> 道路の細分割数 {
    道路の細分割数::try_new(数).unwrap()
}

// @explain @purpose 64ビットの線形合同法で、0以上1未満の実数を求める。テストの道の形を散らすためだけに使う。
pub(super) fn calc次の乱数(状態: &mut u64) -> f64 {
    *状態 = 状態.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    f64::from(u32::try_from(*状態 >> 40).unwrap()) / f64::from(1_u32 << 24)
}

pub(super) fn 単精度(値: f64) -> f32 {
    blitz_math::try_to単精度の無次元量(値).unwrap()
}
