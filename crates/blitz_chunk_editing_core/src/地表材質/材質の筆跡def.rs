//! 材質の筆の1回のドラッグで押し当てた順の列。空の列は履歴へ積まない(`造成の筆跡` と同じ規則)。

use blitz_design::{MValueObject, M不変Data};

use super::材質の押し当てdef::材質の押し当て;
use crate::造成の筆跡の生成Error;

/// 材質の筆跡とは、材質の筆の1回のドラッグで押し当てた順の、1つ以上の材質の押し当ての列のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 材質の筆跡(Vec<材質の押し当て>);

impl M不変Data for 材質の筆跡 {}
impl MValueObject for 材質の筆跡 {}

impl 材質の筆跡 {
    /// 押し当てが1つ以上あることを確かめて作る。
    pub fn try_new(押し当ての列: Vec<材質の押し当て>) -> Result<Self, 造成の筆跡の生成Error> {
        if 押し当ての列.is_empty() {
            return Err(造成の筆跡の生成Error::押し当てが1つも無い);
        }
        Ok(Self(押し当ての列))
    }

    /// 押し当てた順の列。
    pub fn 押し当ての列(&self) -> &[材質の押し当て] {
        &self.0
    }
}
