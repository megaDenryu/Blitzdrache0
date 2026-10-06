//! 盛る筆を1つの通過点へ当てる値。
use crate::{盛る筆, 筆の通過点};
use blitz_design::{M不変データ, M値オブジェクト};
/// 盛る当てとは、盛る筆を1つの通過点へ当てる値である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 盛る当て {
    筆: 盛る筆,
    通過点: 筆の通過点,
}
impl M不変データ for 盛る当て {}
impl M値オブジェクト for 盛る当て {}
impl 盛る当て {
    /// 1回の当てを作る。
    pub fn 生成する(筆: 盛る筆, 通過点: 筆の通過点) -> Self {
        Self { 筆, 通過点 }
    }
    /// この当ての筆。
    pub fn 筆(&self) -> 盛る筆 {
        self.筆
    }
    /// この当ての通過点。
    pub fn 通過点(&self) -> 筆の通過点 {
        self.通過点
    }
}
