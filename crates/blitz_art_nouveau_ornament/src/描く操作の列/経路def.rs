//! 経路。

use blitz_design::M共有される不変Data;

use super::部分経路;

/// @proof @explain @purpose @external @contract 経路とは、塗る・線を引く・切り抜く操作が使う、部分経路を並べたもののことである。Canvas の現在の経路を、その操作の時点で固めたものに当たる。
/// 同じ経路を塗ってから線を引くことが多いので、2つの操作が複製せずに `Arc` で共有して読む。区間を持たない部分経路は持たない(Canvas でも何も描かれない)。
#[derive(Debug, PartialEq)]
pub struct 経路 {
    部分経路list: Vec<部分経路>,
}

impl M共有される不変Data for 経路 {}

impl 経路 {
    /// @explain @contract 部分経路listから作る。作るのは作りかけの経路だけである。
    pub(super) fn from部分経路list(部分経路list: Vec<部分経路>) -> Self {
        Self { 部分経路list }
    }

    /// @explain 足した順の部分経路。
    pub fn 部分経路list(&self) -> &[部分経路] {
        &self.部分経路list
    }

    /// @explain @contract 部分経路を1つも持たないか。空の経路は塗っても線を引いても何も描かない。
    pub fn 空か(&self) -> bool {
        self.部分経路list.is_empty()
    }
}
