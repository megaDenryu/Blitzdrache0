//! @proof @contract @coupled 材質のブラシの1回のドラッグで押し当てた順の列。空の列は履歴へ積まない(`造成のストローク` と同じ規則)。

use blitz_design::{MValueObject, M不変Data};

use super::材質の押し当てdef::材質の押し当て;
use crate::造成のストロークの生成Error;

/// @proof 材質のストロークとは、材質のブラシの1回のドラッグで押し当てた順の、1つ以上の材質の押し当ての列のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 材質のストローク(Vec<材質の押し当て>);

impl M不変Data for 材質のストローク {}
impl MValueObject for 材質のストローク {}

impl 材質のストローク {
    /// @explain @contract 押し当てが1つ以上あることを検査して作る。
    pub fn try_new(押し当ての列: Vec<材質の押し当て>) -> Result<Self, 造成のストロークの生成Error> {
        if 押し当ての列.is_empty() {
            return Err(造成のストロークの生成Error::押し当てが1つも無い);
        }
        Ok(Self(押し当ての列))
    }

    /// @explain 押し当てた順の列。
    pub fn 押し当ての列(&self) -> &[材質の押し当て] {
        &self.0
    }
}
