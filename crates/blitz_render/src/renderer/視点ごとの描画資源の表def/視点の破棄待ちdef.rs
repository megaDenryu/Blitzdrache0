//! @explain @purpose 視点の破棄待ち。レンダラーが視点ごとの描画資源の表の隣に持ち、表がGPUの全作業の完了を待たずに外して返した資源と、外した描画束の視点の可視ID列を、それを使った送信がGPUで終わるまで預かる。
//!
//! 3種類とは、消された視点ごとの描画資源(描き方を変えて外した古い資源を含む)と、寸法を変えて作り直す前の中間画像と、外した描画束のある視点の可視ID列である。どちらの描き方の資源と中間画像も同じ列へ預ける。
//! 3つの列を1つの型にまとめるのは、どれも同じ時点(提示まで到達したフレームの後)に進め、同じ時点(GPUの全作業の完了を待った後)にまとめて片付けるためである。

use super::super::視点ごとの描画資源def::束の可視ID列;
use super::描き方ごとの視点の資源def::{描き方ごとの中間画像, 描き方ごとの視点の資源};
use super::破棄待ちの列;
use crate::vulkan::gpuデバイス::GPUデバイス;

/// @explain 外した視点・中間画像・可視ID列の3つの破棄待ちの列。
#[derive(Default)]
pub(in crate::renderer) struct 視点の破棄待ち {
    視点: 破棄待ちの列<描き方ごとの視点の資源>,
    中間画像: 破棄待ちの列<描き方ごとの中間画像>,
    束の可視id列: 破棄待ちの列<束の可視ID列>,
}

impl 視点の破棄待ち {
    pub(in crate::renderer) fn 視点を預ける(&mut self, 資源: 描き方ごとの視点の資源) {
        self.視点.預ける(資源);
    }

    pub(in crate::renderer) fn 中間画像を預ける(&mut self, 中間画像: 描き方ごとの中間画像) {
        self.中間画像.預ける(中間画像);
    }

    pub(in crate::renderer) fn 束の可視id列を預ける(&mut self, 可視id列: 束の可視ID列) {
        self.束の可視id列.預ける(可視id列);
    }

    pub(in crate::renderer) fn 件数(&self) -> usize {
        self.視点.件数() + self.中間画像.件数() + self.束の可視id列.件数()
    }

    /// @explain 提示まで到達したフレームの後に1回呼ぶ。
    pub(in crate::renderer) fn update提示した後(&mut self, device: &GPUデバイス) {
        self.視点.update提示した後(device);
        self.中間画像.update提示した後(device);
        self.束の可視id列.update提示した後(device);
    }

    /// @contract 前提: 呼び出し元がGPUの全作業の完了を待ってから呼ぶ。
    pub(in crate::renderer) fn 全て破棄する(&mut self, device: &GPUデバイス) {
        self.束の可視id列.全て破棄する(device);
        self.中間画像.全て破棄する(device);
        self.視点.全て破棄する(device);
    }
}
