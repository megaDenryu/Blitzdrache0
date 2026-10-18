//! テストの準備: 時間進行配線の検証が共有する時間進行の構成値を作る。

use blitz_math::秒;

use crate::app::時間進行の構成値;
use crate::app::進める刻み数;

impl 時間進行の構成値 {
    /// 基本刻みは1/60秒、上限は4本である。
    pub(crate) fn fromテスト用の基本刻み60分の1秒と上限4本() -> Self {
        Self::new(秒::new(1.0 / 60.0), 進める刻み数::new(4))
    }
}
