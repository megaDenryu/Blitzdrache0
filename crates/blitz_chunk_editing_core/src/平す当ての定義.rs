//! 当てる前の範囲内の平均へ高さを近づける値。
use crate::{筆の半径, 筆の通過点};
use blitz_design::{M不変データ, M値オブジェクト};
/// 平す当てとは、当てる前の範囲内の平均へ高さを近づける値である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 平す当て {
    半径: 筆の半径,
    通過点: 筆の通過点,
}
impl M不変データ for 平す当て {}
impl M値オブジェクト for 平す当て {}
impl 平す当て {
    /// 1回の当てを作る。
    pub fn 生成する(半径: 筆の半径, 通過点: 筆の通過点) -> Self {
        Self { 半径, 通過点 }
    }
    /// この当ての半径。
    pub fn 半径(&self) -> 筆の半径 {
        self.半径
    }
    /// この当ての通過点。
    pub fn 通過点(&self) -> 筆の通過点 {
        self.通過点
    }
}
