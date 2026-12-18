//! @explain 茎の姿と茎の絵。

use blitz_design::M不変Data;

use super::{成長の割合, 線の区間, 茎の線};
use crate::幾何::三次曲線;
use crate::幾何::数え上げの番号::{calc切り上げた番号, to実数};
use crate::色::色;
use crate::補間と乱数::補間::calc線形補間;

/// @explain 茎の姿とは、ある時刻の1本の茎の、揺れた曲線と伸びと太さと芯の色のことである。茎は毎フレーム、この姿から線を求め直す。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 茎の姿 {
    奥行き: u32,
    曲線: 三次曲線,
    伸び: 成長の割合,
    根元の太さ: f64,
    先の太さ: f64,
    芯の色: 色,
}

impl M不変Data for 茎の姿 {}

impl 茎の姿 {
    /// @explain 集めた値から作る。作るのは場面の配置だけである。
    pub(super) const fn from曲線と伸び(奥行き: u32, 曲線: 三次曲線, 伸び: 成長の割合, 根元の太さ: f64, 先の太さ: f64, 芯の色: 色) -> Self {
        Self {
            奥行き,
            曲線,
            伸び,
            根元の太さ,
            先の太さ,
            芯の色,
        }
    }

    /// @explain 根の茎の番号。小さいほど奥に描く。
    pub const fn 奥行き(&self) -> u32 {
        self.奥行き
    }

    /// @explain 揺れた曲線。
    pub const fn 曲線(&self) -> &三次曲線 {
        &self.曲線
    }

    /// @explain 茎の伸び(0〜1)。曲線の始点から伸びの位置までを描く。
    pub const fn 伸び(&self) -> 成長の割合 {
        self.伸び
    }

    /// @explain @contract 茎の線。曲線の始点から伸びの位置までを、伸びに応じた数(10〜52)の区間の折れ線にし、区間ごとに根元から先へ細くする。JS の `render茎` の点と太さに当たる。
    /// 伸びがほとんど無い茎(0.005以下)は、JS と同じく描かないので None を返す。
    pub fn calc線(&self) -> Option<茎の線> {
        let 伸び = self.伸び.値();
        if 伸び <= 0.005 {
            return None;
        }
        let 刻み数 = calc切り上げた番号(伸び * 52.0, 52).max(10);
        let calc曲線上の点 = |番号: u32| self.曲線.calc点((to実数(番号) / to実数(刻み数)) * 伸び);
        let mut 前の点 = calc曲線上の点(0);
        // @explain @purpose 区間の番号の順に呼び、前の区間の終点を次の区間の始点に使い回す。曲線の上の点を1つにつき1回だけ求める。
        let mut 区間を作る = |番号: u32| {
            let 終点 = calc曲線上の点(番号 + 1);
            let 区間 = 線の区間::from始点と終点と太さ(前の点, 終点, self.calc区間の太さ(番号, 刻み数));
            前の点 = 終点;
            区間
        };
        let 最初の区間 = 区間を作る(0);
        Some(茎の線::from区間と芯の色(最初の区間, (1..刻み数).map(区間を作る).collect(), self.芯の色))
    }

    // @explain @contract 区間の太さ。根元から先へ、区間の番号を区間の数で割った割合の0.8乗で太さを補間し、0.6より細くしない。
    fn calc区間の太さ(&self, 区間の番号: u32, 区間の数: u32) -> f64 {
        calc線形補間(self.根元の太さ, self.先の太さ, (to実数(区間の番号) / to実数(区間の数)).powf(0.8)).max(0.6)
    }
}
