//! @explain 場面の番号: 人物定義の会話の場面の List の中での、0から数えた位置。コマンドと確認と、進行に照らした結果と場面の警告が使う。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 場面の番号とは、人物定義の会話の場面を書いた順に並べたとき、その場面が何番目かを0から数えた位置のことである。
/// コマンドが場面を名指す番号であり、場面の警告も同じ型で場面を指す。警告の文と人物のフォルダーの問題の文は、利用者へ1から数えた番号を見せるので、文に書くときは `to1始まりの場面番号` を使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 場面の番号 {
    位置: usize,
}

impl M不変Data for 場面の番号 {}
impl MValueObject for 場面の番号 {}

impl 場面の番号 {
    /// @explain 0から数えた位置から作る。
    pub fn from位置(位置: usize) -> Self {
        Self { 位置 }
    }

    /// @explain 0から数えた位置。
    pub fn 位置(&self) -> usize {
        self.位置
    }

    /// @explain 1から数える場面番号。警告の文と人物のフォルダーの問題の文に書く、利用者へ見せる数え方である。
    pub fn to1始まりの場面番号(&self) -> usize {
        self.位置 + 1
    }
}
