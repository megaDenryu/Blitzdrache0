//! @explain @purpose 1回の実行から採れた値の形と、生値ファイルへの書き出し。担当するのは値の形と、順序を落とさずに残すことである。
//! フレーム(刻み)別の値は`raw.tsv`、直近の標本の集約と方式ごとの量は`window.tsv`へ分ける。
//! 1つのファイルに混ぜると、1行が持つ意味(1刻みの値か、1実行の集約か)を列の中身から読み分けることになる。

#[path = "record/cpu参照との差の観測def.rs"]
mod cpu参照との差の観測def;
#[path = "record/write.rs"]
mod write;
#[path = "record/再現性の観測def.rs"]
mod 再現性の観測def;
#[path = "record/収束の観測def.rs"]
mod 収束の観測def;
#[path = "record/検証層の観測def.rs"]
mod 検証層の観測def;
#[path = "record/資源の観測def.rs"]
mod 資源の観測def;
#[path = "record/題材の観測def.rs"]
mod 題材の観測def;

pub(super) use cpu参照との差の観測def::CPU参照との差の観測;
pub(super) use write::{try_write直近の標本の集約, try_生値を書く};
pub(super) use 再現性の観測def::再現性の観測;
pub(super) use 収束の観測def::収束の観測;
pub(super) use 検証層の観測def::検証層の観測;
pub(super) use 資源の観測def::資源の観測;
pub(super) use 題材の観測def::題材の観測;

use super::schedule::実行条件;

/// @explain 題材とGPU時間以外の、1実行が報告する量。報告の6つの行に1つずつ、名前の付いた値の組を持つ。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 方式の観測 {
    pub(super) 題材: 題材の観測,
    pub(super) 検証層: 検証層の観測,
    pub(super) 再現性: 再現性の観測,
    pub(super) 収束: 収束の観測,
    pub(super) 参照との差: CPU参照との差の観測,
    pub(super) 資源: 資源の観測,
}

/// @contract @explain 1回の実行の標本。`区間別`の添字は`intervals::全区間一覧(方式)`の添字である。
pub(super) struct 一標本 {
    pub(super) 実行番号: usize,
    pub(super) 周回番号: usize,
    pub(super) 順序位置: usize,
    pub(super) 条件: 実行条件,
    pub(super) 区間別: Vec<区間の分布>,
    pub(super) 観測: 方式の観測,
    pub(super) 直近の標本数: usize,
    pub(super) フレーム別の値一覧: Vec<フレーム別の生値>,
}

impl 一標本 {
    pub(super) fn 条件名(&self) -> String {
        self.条件.名前()
    }

    /// @coupled 一刻みの合計の分布。並びの先頭が合計であることは`intervals::全区間一覧`が保証する。
    pub(super) fn 合計の分布(&self) -> 区間の分布 {
        self.区間別[0]
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 区間の分布 {
    pub(super) 平均ミリ秒: f64,
    pub(super) p50ミリ秒: f64,
    pub(super) p95ミリ秒: f64,
    pub(super) 標本数: u64,
}

impl 区間の分布 {
    pub(super) fn 標本数を数へ(self) -> usize {
        usize::try_from(self.標本数).unwrap_or(usize::MAX)
    }
}

/// @explain フレーム1枚ぶんの1区間の値。直近の標本へ入る前の生の値である。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct フレーム別の生値 {
    pub(super) 読み取り順: u64,
    pub(super) 区間名: String,
    pub(super) 経過ミリ秒: f64,
}
