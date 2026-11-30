//! 描画を終えた材料: 開発用の起動の描画で、本体が描画1回を終えたときに、描き終えたかを問う前に開発用の起動へ渡す、この描画の時刻と自動露出の収束を待つ時間の組。
//! 時計を読むのは本体のイベントループの出来事を受ける側であり、開発用の起動は時計を自分で読まず、この値で受ける。

use std::time::{Duration, Instant};

use blitz_design::{MValueObject, M不変Data};

use crate::再描画の予定def::自動露出の収束を待つ時間;

/// 描画を終えた材料とは、この描画の時刻(本体がこの描画の出来事を受けたときに読んだ時刻)と、自動露出が範囲の端から端まで動くのにかかる時間(エンジンの自動露出の定数から導いた見込み)の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 描画を終えた材料 {
    今: Instant,
    収束を待つ時間: Duration,
}

impl M不変Data for 描画を終えた材料 {}
impl MValueObject for 描画を終えた材料 {}

impl 描画を終えた材料 {
    /// この描画の時刻と、再描画の予定が持つ自動露出の収束を待つ時間から作る。
    pub(crate) fn from今と収束を待つ時間(今: Instant, 収束を待つ時間: 自動露出の収束を待つ時間) -> Self {
        Self {
            今,
            収束を待つ時間: 収束を待つ時間.長さ(),
        }
    }

    /// この描画の時刻。
    pub fn 今(&self) -> Instant {
        self.今
    }

    /// 自動露出の収束を待つ時間。
    pub fn 自動露出の収束を待つ時間(&self) -> Duration {
        self.収束を待つ時間
    }
}
