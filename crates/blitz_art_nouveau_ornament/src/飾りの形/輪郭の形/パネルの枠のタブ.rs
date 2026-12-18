//! パネルの枠の、前に出ているタブの要所と、枠の範囲。

use crate::幾何::{幅と高さ, 点, 矩形};
use crate::補間と乱数::補間::calc線形補間 as 内分;

const 右肩のくびれ: f64 = 9.0;
const 上辺の凹み: f64 = 3.5;
pub(super) const 裾の広がり: f64 = 22.0;
pub(super) const 左のくびれ: f64 = 4.0;
const 角の半径: f64 = 12.0;
pub(super) const 間隔: f64 = 3.0;

#[derive(Debug, Clone, Copy)]
pub(super) struct 枠の範囲 {
    pub(super) 左端: f64,
    pub(super) 右端: f64,
    pub(super) 下端: f64,
    pub(super) 角: f64,
}

impl 枠の範囲 {
    pub(super) fn from枠の大きさとタブの底(枠の大きさ: 幅と高さ, タブの底: f64) -> Self {
        Self {
            左端: 1.5,
            右端: 60.0_f64.max(枠の大きさ.幅() - 1.5),
            下端: (タブの底 + 20.0).max(枠の大きさ.高さ() - 1.5),
            角: 角の半径,
        }
    }
}

/// @explain タブの要所とは、前に出ているタブの上辺と右肩の、輪郭が通る点のことである。
#[derive(Debug, Clone, Copy)]
pub(super) struct タブの要所 {
    pub(super) 高さ: f64,
    pub(super) 左に寄せたか: bool,
    pub(super) 左の山: 点,
    pub(super) 谷: 点,
    pub(super) 右の山: 点,
    pub(super) 張り出し: 点,
    pub(super) 右のくびれ: 点,
    pub(super) 右の裾: 点,
}

impl タブの要所 {
    pub(super) fn fromタブと範囲(タブ: 矩形, 範囲: &枠の範囲) -> Self {
        let (タブの左, タブの右, タブの上, タブの底) = (タブ.左(), タブ.右下().x(), タブ.上(), タブ.右下().y());
        let 高さ = 16.0_f64.max(タブの底 - タブの上);
        let 幅 = 40.0_f64.max(タブの右 - タブの左);
        let 左に寄せたか = タブの左 <= 範囲.左端 + 14.0;
        let 左の山x = if 左に寄せたか { 範囲.左端 + 18.0_f64.min(幅 * 0.22) } else { タブの左 + 16.0_f64.min(幅 * 0.2) };
        let 右の山x = (左の山x + 20.0).max(タブの右 - 6.0);
        let くびれ = 右肩のくびれ.min(幅 * 0.3);
        Self {
            高さ,
            左に寄せたか,
            左の山: 点::from座標(左の山x, タブの上),
            谷: 点::from座標(内分(左の山x, 右の山x, 0.48), タブの上 + 上辺の凹み.min(高さ * 0.36)),
            右の山: 点::from座標(右の山x, タブの上 + 1.5),
            張り出し: 点::from座標(右の山x + 3.0_f64.min(くびれ * 0.28), タブの上 + 高さ * 0.19),
            右のくびれ: 点::from座標(右の山x - くびれ, タブの上 + 高さ * 0.56),
            右の裾: 点::from座標((範囲.右端 - 範囲.角 - 2.0).min(右の山x + 裾の広がり), タブの底),
        }
    }
}
