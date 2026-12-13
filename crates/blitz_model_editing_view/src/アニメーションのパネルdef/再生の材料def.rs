//! 再生の材料: 木を組むために層6から届いた状態から取り出した、再生位置と再生の状態の組。
//! 再生位置はアニメーションクリップの中の時刻のまま持ち、秒への変換は文字に整形する箇所だけで行う。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::アニメーションクリップの中の時刻;

use crate::姿勢とアニメーションの状態def::再生の状態;

/// 再生の材料とは、再生位置と再生の状態の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 再生の材料 {
    位置: アニメーションクリップの中の時刻,
    状態: 再生の状態,
}

impl M不変Data for 再生の材料 {}
impl MValueObject for 再生の材料 {}

impl 再生の材料 {
    /// 再生位置と再生の状態から作る。
    pub(super) fn from位置と状態(位置: アニメーションクリップの中の時刻, 状態: 再生の状態) -> Self {
        Self { 位置, 状態 }
    }

    /// 再生位置。
    pub(super) fn 位置(&self) -> アニメーションクリップの中の時刻 {
        self.位置
    }

    /// 再生の状態。
    pub(super) fn 状態(&self) -> 再生の状態 {
        self.状態
    }
}
