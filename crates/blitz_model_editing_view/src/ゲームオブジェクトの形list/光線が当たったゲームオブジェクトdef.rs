//! 光線が当たったゲームオブジェクト: 視線の光線が、映しているプレハブの形の面にいちばん手前で当たったゲームオブジェクトと、光線の始点から当たった面までの距離の組。
//! 参照: `_doc/設計/物のモードの実装の設計.md` の契約C2。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::大域メートル;
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;

/// 光線が当たったゲームオブジェクトとは、光線がいちばん手前で当たった形のゲームオブジェクトの識別子と、光線の始点からその面までのワールドの距離の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 光線が当たったゲームオブジェクト {
    ゲームオブジェクト: ゲームオブジェクトの識別子,
    距離: 大域メートル,
}

impl M不変Data for 光線が当たったゲームオブジェクト {}
impl MValueObject for 光線が当たったゲームオブジェクト {}

impl 光線が当たったゲームオブジェクト {
    /// 当たったゲームオブジェクトと、光線の始点からの距離から作る。
    pub(crate) fn fromゲームオブジェクトと距離(ゲームオブジェクト: ゲームオブジェクトの識別子, 距離: 大域メートル) -> Self {
        Self { ゲームオブジェクト, 距離 }
    }

    /// 当たったゲームオブジェクトの識別子。
    pub fn ゲームオブジェクト(&self) -> ゲームオブジェクトの識別子 {
        self.ゲームオブジェクト
    }

    /// 光線の始点から当たった面までのワールドの距離。
    pub fn 距離(&self) -> 大域メートル {
        self.距離
    }

    // この当たりが相手より手前か。距離が等しければ、識別子の小さいほうを手前とする。
    pub(super) fn 相手より手前か(&self, 相手: &Self) -> bool {
        match self.距離.値().total_cmp(&相手.距離.値()) {
            std::cmp::Ordering::Less => true,
            std::cmp::Ordering::Greater => false,
            std::cmp::Ordering::Equal => self.ゲームオブジェクト < 相手.ゲームオブジェクト,
        }
    }
}
