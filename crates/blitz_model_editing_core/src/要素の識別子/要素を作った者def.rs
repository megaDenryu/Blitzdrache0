//! 要素を作った者: 要素を作った操作が属する層。

use blitz_design::{MValueObject, M不変Data};

use crate::層の識別子;

/// 要素を作った者とは、要素を作った操作を指す値のことである。今は、操作が属する層の識別子だけを持つ。
/// 手作業の箱の中の何番目の操作かを足すときも、外から見た形(この型の名前と `層()`)が変わらないように、層の識別子を包んである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 要素を作った者 {
    層: 層の識別子,
}

impl M不変Data for 要素を作った者 {}
impl MValueObject for 要素を作った者 {}

impl 要素を作った者 {
    /// 層の識別子から、その層の操作を指す値を作る。
    pub fn from層(層: 層の識別子) -> Self {
        Self { 層 }
    }

    /// 操作が属する層の識別子。
    pub fn 層(&self) -> 層の識別子 {
        self.層
    }
}
