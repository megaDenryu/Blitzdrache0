//! 配置の基準。

use blitz_design::{MValueObject, M不変Data};

use super::{割合の点, 基準の長さ};
use crate::幾何::{幅と高さ, 点};

/// 配置の基準とは、1本の根の茎(とその子孫)をパネルへ当てはめるときの基準の長さ・奥行き・パネルの大きさの組のことである。奥行きは根の茎の番号であり、小さいほど奥に描く。JS の `配置の基準` に当たる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 配置の基準 {
    基準の長さ: 基準の長さ,
    奥行き: u32,
    幅と高さ: 幅と高さ,
}

impl M不変Data for 配置の基準 {}
impl MValueObject for 配置の基準 {}

impl 配置の基準 {
    /// 基準の長さ・奥行き・パネルの大きさから作る。
    pub const fn from基準の長さと奥行き(基準の長さ: 基準の長さ, 奥行き: u32, 幅と高さ: 幅と高さ) -> Self {
        Self { 基準の長さ, 奥行き, 幅と高さ }
    }

    /// 場面の基準の長さ。
    pub const fn 基準の長さ(&self) -> 基準の長さ {
        self.基準の長さ
    }

    /// 根の茎の奥行き。
    pub const fn 奥行き(&self) -> u32 {
        self.奥行き
    }

    /// 割合の点を、パネルの大きさに当てはめた点にする。JS の `toピクセル` に当たる。
    pub fn calc画素の点(&self, 割合の点: 割合の点) -> 点 {
        割合の点.calc画素の点(self.幅と高さ)
    }
}
