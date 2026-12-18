//! @explain 茎の線。

use blitz_design::M不変Data;

use super::{線の区間, 茎の筆};
use crate::色::{リトグラフの色, 色};

const インクの追加の太さ: f64 = 1.9; // 芯の色の線の外に、インクの輪郭がこの太さだけはみ出す

/// @explain @contract 茎の線とは、茎の曲線を始点から伸びの位置まで折れ線にした、1つ以上の線の区間の列と、芯の色のことである。
/// 区間は根元から先へ並び、前の区間の終点が次の区間の始点になる。区間の太さは根元から先へ細くなる。
#[derive(Debug, Clone, PartialEq)]
pub struct 茎の線 {
    最初の区間: 線の区間,
    続きの区間list: Vec<線の区間>,
    芯の色: 色,
}

impl M不変Data for 茎の線 {}

impl 茎の線 {
    // @explain @purpose 最初の区間と続きの区間の列と芯の色から作る。区間を1つ以上持つことを、最初の区間を別に受けて型で保つ。作るのは茎の姿だけである。
    pub(super) const fn from区間と芯の色(最初の区間: 線の区間, 続きの区間list: Vec<線の区間>, 芯の色: 色) -> Self {
        Self {
            最初の区間, 続きの区間list, 芯の色
        }
    }

    pub const fn 最初の区間(&self) -> &線の区間 {
        &self.最初の区間
    }

    /// @explain 根元の区間に続く区間。先へ向かって並ぶ。区間が1つだけの茎の線では空である。
    pub fn 続きの区間list(&self) -> &[線の区間] {
        &self.続きの区間list
    }

    /// @explain 線を引く順に並べた筆。濃茶のインクで輪郭を引き、その上に芯の色で内側を引く。JS の `render茎` の2回の `render茎の線` に当たる。
    pub const fn 筆list(&self) -> [茎の筆; 2] {
        [茎の筆::from色と追加の太さ(リトグラフの色::インク, インクの追加の太さ), 茎の筆::from色と追加の太さ(self.芯の色, 0.0)]
    }
}
