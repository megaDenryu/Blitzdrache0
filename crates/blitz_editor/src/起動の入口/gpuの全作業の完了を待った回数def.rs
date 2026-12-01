//! 開発用の起動が描いた後の材料から読む、レンダラーが GPU の全作業の完了を待った回数の累計。
//! 1つのウインドウの寸法を変えてもほかのウインドウの描画を止めないこと(性能の要求6)を、この回数が増えないことで確かめられるようにする。

use blitz_design::{M不変Data, M観測結果};
use blitz_render::レンダラー;

/// GPUの全作業の完了を待った回数とは、レンダラーが GPU の全作業の完了を待った回数のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct GPUの全作業の完了を待った回数 {
    回数: u64,
}

impl M不変Data for GPUの全作業の完了を待った回数 {}
impl M観測結果 for GPUの全作業の完了を待った回数 {}

impl GPUの全作業の完了を待った回数 {
    /// レンダラーを作ってから今までの累計を読む。
    pub(crate) fn fromレンダラー(レンダラー: &レンダラー) -> Self {
        Self {
            回数: レンダラー.観測().gpuの全作業の完了を待った回数(),
        }
    }

    /// 回数。
    pub fn 回数(self) -> u64 {
        self.回数
    }
}
