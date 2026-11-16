//! 面の役: 面が、作った操作の中でどういう役で作られたか。

use blitz_design::{MValueObject, M不変Data};

use crate::箱の面のマス目;

/// 面の役とは、面を作った操作の中で、その面が果たす役のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum 面の役 {
    /// 箱の面のマス目。向きと、面の2つの軸の上の既約分数の区間で持つ。元の要素は無い。
    箱の面のマス目(箱の面のマス目),
    /// 鏡の像。鏡に写す層が、元の面を鏡の面で写して作った面である。元の要素は写した元の面1つである。
    鏡の像,
}

impl M不変Data for 面の役 {}
impl MValueObject for 面の役 {}
