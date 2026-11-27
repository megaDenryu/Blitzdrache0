//! ケシの花の茎に付ける葉の位置と向き。

use blitz_design::M不変Data;

use crate::器官の絵::ケシの葉と実::{ケシの葉, 茎に付くケシの葉};
use crate::幾何::角;
use crate::植物::付ける器官;

/// ケシの葉の配置とは、ケシの茎に付ける葉の絵、付け根、相対の向きのことである。
#[derive(Debug, Clone)]
pub struct ケシの葉の配置 {
    付け根: f64,
    相対の向き: 角,
    葉: ケシの葉,
}

impl M不変Data for ケシの葉の配置 {}

impl ケシの葉の配置 {
    /// 付け根、相対の向き、葉の絵から配置を作る。
    pub const fn from付け根と向きと葉(付け根: f64, 相対の向き: 角, 葉: ケシの葉) -> Self {
        Self { 付け根, 相対の向き, 葉 }
    }

    pub(super) fn to付ける器官(self) -> 付ける器官 {
        茎に付くケシの葉(self.付け根, self.相対の向き, self.葉)
    }
}
