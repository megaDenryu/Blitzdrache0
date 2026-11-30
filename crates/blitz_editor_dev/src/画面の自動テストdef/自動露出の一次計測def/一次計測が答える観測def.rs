//! 一次計測が答える観測: 自動露出の一次計測が区間と起点から求めて画面の自動テストの結果へ渡す、落ち着くまでの描画の数と経過時間と、補正段の範囲。

use std::time::Duration;

use blitz_design::{M不変Data, M観測結果};
use blitz_engine::sky::露出補正段;

/// 落ち着くまでの経過とは、区間の始まりの観測から数えて補正段が落ち着いた最初の観測までの、描画の数と経過時間のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 落ち着くまでの経過 {
    描画の数: usize,
    経過時間: Duration,
}

impl M不変Data for 落ち着くまでの経過 {}
impl M観測結果 for 落ち着くまでの経過 {}

impl 落ち着くまでの経過 {
    /// 区間の始まりから数えた描画の数と経過時間から作る。
    pub(crate) fn new(描画の数: usize, 経過時間: Duration) -> Self {
        Self { 描画の数, 経過時間 }
    }

    /// 区間の始まりの観測から、落ち着いた最初の観測までの描画の数。
    pub(crate) fn 描画の数(&self) -> usize {
        self.描画の数
    }

    /// 区間の始まりの観測から、落ち着いた最初の観測までの経過時間。
    pub(crate) fn 経過時間(&self) -> Duration {
        self.経過時間
    }
}

/// 補正段の範囲とは、ある観測から最後までに読んだ追従中の補正段の最小と最大のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 補正段の範囲 {
    最小: 露出補正段,
    最大: 露出補正段,
}

impl M不変Data for 補正段の範囲 {}
impl M観測結果 for 補正段の範囲 {}

impl 補正段の範囲 {
    /// 補正段1つだけの範囲。
    pub(crate) fn from補正段1つ(補正段: 露出補正段) -> Self {
        Self { 最小: 補正段, 最大: 補正段 }
    }

    /// 補正段を含めるよう広げた範囲を返す。
    pub(crate) fn 補正段を含めた範囲(self, 補正段: 露出補正段) -> Self {
        Self {
            最小: if 補正段 < self.最小 { 補正段 } else { self.最小 },
            最大: if 補正段 > self.最大 { 補正段 } else { self.最大 },
        }
    }

    /// 報告の行へ出す表記。
    pub(crate) fn 表記(&self) -> String {
        format!("{:.2}EVから{:.2}EVまで", self.最小.値(), self.最大.値())
    }
}
