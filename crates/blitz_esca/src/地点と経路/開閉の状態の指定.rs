//! @explain @contract @purpose 経路の開閉の状態を作るための指定。閉じている経路と出来事が触れた経路の2つのリストを、私有のフィールドで持つ。
//! 状態へは `経路の開閉の規則::try_指定を地図で確かめて状態を作る` だけが変える。2つのリストを同じ型の2引数で受けず、名前の違う2つのメソッドで1つずつ受けるのは、取り違えても型が通るためである。
//! 出来事が触れた経路も受け取るのは、保存からの復元のように途中の状態を作り直すとき、出来事が予定に勝つという裁定の効果を黙って消さないためである。

use blitz_design::{MParameter, MValueObject, M不変Data};

use super::封鎖できる経路::封鎖できる経路の識別子;

/// @explain @contract 経路の開閉の状態を作るための指定。検査は規則が自分の地図で行う。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 経路の開閉の状態Parameter {
    閉じている経路: Vec<封鎖できる経路の識別子>,
    出来事が触れた経路: Vec<封鎖できる経路の識別子>,
}

impl M不変Data for 経路の開閉の状態Parameter {}
impl MParameter for 経路の開閉の状態Parameter {}
impl MValueObject for 経路の開閉の状態Parameter {}

impl 経路の開閉の状態Parameter {
    /// @explain 閉じている経路を持ち、出来事が触れた経路を持たない指定。
    pub fn from閉じている経路(閉じている経路: Vec<封鎖できる経路の識別子>) -> Self {
        Self {
            閉じている経路,
            出来事が触れた経路: Vec::new(),
        }
    }

    #[must_use]
    pub fn with出来事が触れた経路(self, 出来事が触れた経路: Vec<封鎖できる経路の識別子>) -> Self {
        Self { 出来事が触れた経路, ..self }
    }

    pub fn 閉じている経路(&self) -> &[封鎖できる経路の識別子] {
        &self.閉じている経路
    }

    pub fn 出来事が触れた経路(&self) -> &[封鎖できる経路の識別子] {
        &self.出来事が触れた経路
    }

    /// @explain @purpose 指定を消費して、2つのリストを複製せずに移す。規則が地図で確認した後に、状態が自分の集合へ移すために使う。
    pub(super) fn into経路の並び(self) -> 指定から取り出した経路の並び {
        指定から取り出した経路の並び {
            閉じている経路: self.閉じている経路,
            出来事が触れた経路: self.出来事が触れた経路,
        }
    }
}

/// @explain @purpose 状態の指定を消費して取り出した2つのリスト。`地点と経路` の外へ出さない受け渡しの値であり、2つのリストを名前で区別して取り違えを防ぐ。
pub(super) struct 指定から取り出した経路の並び {
    pub(super) 閉じている経路: Vec<封鎖できる経路の識別子>,
    pub(super) 出来事が触れた経路: Vec<封鎖できる経路の識別子>,
}
