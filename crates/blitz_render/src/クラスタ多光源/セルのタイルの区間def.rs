//! @explain @purpose @contract セルのタイルの区間という、1つのセルのタイルが占める正規化装置座標の横と縦の区間の組。触れる状態を持たず、
//! 担うのは2つの区間を軸の名前で配ることである。
//!
//! 長さ2の組で返さず名前の付いた型にするのは、横と縦を取り違えても型検査を通るのを防ぐためである。
//! 正規化装置座標は横が右、縦が下を正とする。ビュー空間の広がりへ直す掛け方は映し方ごとの写像が持つ。

use super::interval::区間;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct セルのタイルの区間 {
    横: 区間<f32>,
    縦: 区間<f32>,
}

impl セルのタイルの区間 {
    pub(super) fn new(横: 区間<f32>, 縦: 区間<f32>) -> Self {
        Self { 横, 縦 }
    }

    pub(super) fn 横(self) -> 区間<f32> {
        self.横
    }

    pub(super) fn 縦(self) -> 区間<f32> {
        self.縦
    }
}
