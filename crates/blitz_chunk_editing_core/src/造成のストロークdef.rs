//! @explain @contract 1回のドラッグで押し当てた順の列。空の列は履歴へ積まない。
use crate::造成の押し当て;
use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 造成のストロークとは、1回のドラッグで押し当てた順の、1つ以上の造成の押し当ての列である。
#[derive(Debug, Clone, PartialEq)]
pub struct 造成のストローク(Vec<造成の押し当て>);
impl M不変Data for 造成のストローク {}
impl MValueObject for 造成のストローク {}
impl 造成のストローク {
    /// @contract 押し当てが1つ以上あることを確認する。
    pub fn try_new(押し当ての列: Vec<造成の押し当て>) -> Result<Self, 造成のストロークの生成Error> {
        if 押し当ての列.is_empty() {
            return Err(造成のストロークの生成Error::押し当てが1つも無い);
        }
        Ok(Self(押し当ての列))
    }
    /// @explain 押し当てた順の列。
    pub fn 押し当ての列(&self) -> &[造成の押し当て] {
        &self.0
    }
}
/// @explain 造成のストロークの生成Errorとは、ドラッグで受け付けた押し当てが無い理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 造成のストロークの生成Error {
    #[error("ストロークの押し当てが1つも無い")]
    押し当てが1つも無い,
}
impl M不変Data for 造成のストロークの生成Error {}
impl MValueObject for 造成のストロークの生成Error {}
