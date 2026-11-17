//! 1回のドラッグで押し当てた順の列。空の列は履歴へ積まない。
use crate::造成の押し当て;
use blitz_design::{MValueObject, M不変Data};

/// 造成の筆跡とは、1回のドラッグで押し当てた順の、1つ以上の造成の押し当ての列である。
#[derive(Debug, Clone, PartialEq)]
pub struct 造成の筆跡(Vec<造成の押し当て>);
impl M不変Data for 造成の筆跡 {}
impl MValueObject for 造成の筆跡 {}
impl 造成の筆跡 {
    /// 押し当てが1つ以上あることを確かめる。
    pub fn try_new(押し当ての列: Vec<造成の押し当て>) -> Result<Self, 造成の筆跡の生成Error> {
        if 押し当ての列.is_empty() {
            return Err(造成の筆跡の生成Error::押し当てが1つも無い);
        }
        Ok(Self(押し当ての列))
    }
    /// 押し当てた順の列。
    pub fn 押し当ての列(&self) -> &[造成の押し当て] {
        &self.0
    }
}
/// 造成の筆跡の生成Errorとは、ドラッグで受け付けた押し当てが無い理由である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 造成の筆跡の生成Error {
    /// 押し当てが1つも無い。
    #[error("筆跡の押し当てが1つも無い")]
    押し当てが1つも無い,
}
impl M不変Data for 造成の筆跡の生成Error {}
impl MValueObject for 造成の筆跡の生成Error {}
