//! 場面の番号: 人物定義の会話の場面の List の中での、0から数えた位置。

use blitz_design::{MValueObject, M不変Data};

/// 場面の番号とは、人物定義の会話の場面を書いた順に並べたとき、その場面が何番目かを0から数えた位置のことである。
/// 警告の文と `場面の警告` の `場面番号` は1から数える別の数であり、この値と混ぜない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 場面の番号 {
    位置: usize,
}

impl M不変Data for 場面の番号 {}
impl MValueObject for 場面の番号 {}

impl 場面の番号 {
    /// 0から数えた位置から作る。
    pub fn from位置(位置: usize) -> Self {
        Self { 位置 }
    }

    // 1から数える場面番号から作る。場面番号は1以上であり、0が来ても最初の場面として扱う。
    pub(crate) fn from1始まりの場面番号(場面番号: usize) -> Self {
        Self { 位置: 場面番号.saturating_sub(1) }
    }

    /// 0から数えた位置。
    pub fn 位置(&self) -> usize {
        self.位置
    }

    /// 1から数える場面番号。警告の文と `場面の警告` の `場面番号` と同じ数え方である。
    pub fn to1始まりの場面番号(&self) -> usize {
        self.位置.saturating_add(1)
    }
}
