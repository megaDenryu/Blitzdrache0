//! @explain @purpose 描画を終えた材料とは、この描画の時刻と自動露出の収束を待つ時間の組のことである。本体は描画を終えるとこの材料を `on描画を終えた` に渡し、開発用の起動が終わっていれば結果を受け取る。
//! 時計を読むのは本体のイベントループの出来事を受ける側であり、開発用の起動は時計を自分で読まず、この値で受ける。

use std::time::{Duration, Instant};

use blitz_design::{MValueObject, M不変Data};

use crate::再描画の予定def::自動露出の収束を待つ時間;

/// @explain 描画を終えた材料とは、この描画の時刻(本体がこの描画の出来事を受けたときに読んだ時刻)と、自動露出が範囲の端から端まで動くのにかかる時間(エンジンの自動露出の定数から導いた見込み)の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 描画を終えた材料 {
    この描画の時刻: Instant,
    収束を待つ時間: Duration,
}

impl M不変Data for 描画を終えた材料 {}
impl MValueObject for 描画を終えた材料 {}

impl 描画を終えた材料 {
    pub(crate) fn fromこの描画の時刻と収束を待つ時間(この描画の時刻: Instant, 収束を待つ時間: 自動露出の収束を待つ時間) -> Self {
        Self {
            この描画の時刻,
            収束を待つ時間: 収束を待つ時間.長さ(),
        }
    }

    pub fn この描画の時刻(&self) -> Instant {
        self.この描画の時刻
    }

    pub fn 自動露出の収束を待つ時間(&self) -> Duration {
        self.収束を待つ時間
    }
}
