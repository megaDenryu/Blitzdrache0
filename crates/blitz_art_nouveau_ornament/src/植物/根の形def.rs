//! 根の形。

use blitz_design::{MValueObject, M不変Data};

use super::{割合の点, 配置の基準};
use crate::幾何::三次曲線;

/// 根の形とは、根の茎の形を決める4つの制御点(始点・始点の側の制御点・終点の側の制御点・終点)を、パネルに対する割合で書いたもののことである。JS の `形: [[x,y],…]` に当たる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 根の形 {
    始点: 割合の点,
    制御点1: 割合の点,
    制御点2: 割合の点,
    終点: 割合の点,
}

impl M不変Data for 根の形 {}
impl MValueObject for 根の形 {}

impl 根の形 {
    /// 4つの制御点から作る。
    pub const fn from始点と制御点と終点(始点: 割合の点, 制御点1: 割合の点, 制御点2: 割合の点, 終点: 割合の点) -> Self {
        Self { 始点, 制御点1, 制御点2, 終点 }
    }

    /// パネルの大きさに当てはめた三次曲線。
    pub fn calc三次曲線(&self, 基準: &配置の基準) -> 三次曲線 {
        三次曲線::from始点と制御点と終点(基準.calc画素の点(self.始点), 基準.calc画素の点(self.制御点1), 基準.calc画素の点(self.制御点2), 基準.calc画素の点(self.終点))
    }
}
