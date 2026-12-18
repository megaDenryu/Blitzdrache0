//! @purpose @explain 自動露出の時間適応の回帰テストが共有する準備。固定の刻み幅で適応状態を進めた系列を作る。

#![allow(clippy::unwrap_used)]

use blitz_math::秒;

use crate::sky::露出補正段;
use crate::自動露出::{try_calc次の適応状態, 露出の適応速度, 露出適応状態};

pub(crate) const 刻み幅: f32 = 0.1;

pub(crate) fn 補正段(値: f32) -> 露出補正段 {
    露出補正段::try_new(値).unwrap()
}

pub(crate) fn calc系列(初期: 露出適応状態, 目標: 露出補正段, 歩数: usize) -> Vec<f32> {
    let 速度 = 露出の適応速度::default();
    let mut 状態 = 初期;
    let mut 系列 = Vec::new();
    for _ in 0..歩数 {
        状態 = try_calc次の適応状態(状態, 目標, 秒::new(刻み幅), 速度).unwrap();
        系列.push(状態.補正段().unwrap().値());
    }
    系列
}
