//! 1回のドラッグで当てた順の列。空の列は履歴へ積まない。
use crate::造成の当て;
use blitz_design::{M不変データ, M値オブジェクト};

/// 造成筆致とは、1回のドラッグで当てた順の、1つ以上の造成の当ての列である。
#[derive(Debug, Clone, PartialEq)]
pub struct 造成筆致(Vec<造成の当て>);
impl M不変データ for 造成筆致 {}
impl M値オブジェクト for 造成筆致 {}
impl 造成筆致 {
    /// 当てが1つ以上あることを確かめる。
    pub fn 生成する(当ての列: Vec<造成の当て>) -> Result<Self, 造成筆致の失敗> {
        if 当ての列.is_empty() {
            return Err(造成筆致の失敗::当てが1つも無い);
        }
        Ok(Self(当ての列))
    }
    /// 当てた順の列。
    pub fn 当ての列(&self) -> &[造成の当て] {
        &self.0
    }
}
/// 造成筆致の失敗とは、ドラッグで受け付けた当てが無い理由である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 造成筆致の失敗 {
    /// 当てが1つも無い。
    #[error("造成筆致の当てが1つも無い")]
    当てが1つも無い,
}
impl M不変データ for 造成筆致の失敗 {}
impl M値オブジェクト for 造成筆致の失敗 {}
