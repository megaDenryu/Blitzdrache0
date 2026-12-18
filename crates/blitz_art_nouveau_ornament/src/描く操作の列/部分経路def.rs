//! 部分経路。

use blitz_design::{MValueObject, M不変Data};

use super::経路の区間;
use crate::幾何::点;

/// @proof @external @contract 部分経路とは、始点から区間を順につないだ1本の線のことである。Canvas の subpath に当たる。区間を1つ以上持つ。
/// 閉じた部分経路は、終わりの点から始点へ戻る直線を持つものとして線を引く。塗るときと切り抜くときは、閉じていなくても閉じたものとして扱う(Canvas と同じ)。
#[derive(Debug, Clone, PartialEq)]
pub struct 部分経路 {
    始点: 点,
    区間list: Vec<経路の区間>,
    閉じているか: bool,
}

impl M不変Data for 部分経路 {}
impl MValueObject for 部分経路 {}

impl 部分経路 {
    /// @explain @contract 始点と区間と閉じているかから作る。作るのは作りかけの経路だけであり、区間が1つ以上あることはそこで確認する。
    pub(super) fn from始点と区間list(始点: 点, 区間list: Vec<経路の区間>, 閉じているか: bool) -> Self {
        Self { 始点, 区間list, 閉じているか }
    }

    /// @explain 始まりの点(写した後)。
    pub fn 始点(&self) -> 点 {
        self.始点
    }

    /// @explain 始点から順につなぐ区間。
    pub fn 区間list(&self) -> &[経路の区間] {
        &self.区間list
    }

    /// @explain @external Canvas の `closePath` で閉じたか。
    pub fn 閉じているか(&self) -> bool {
        self.閉じているか
    }
}
