//! @explain 動機を作れなかったときの失敗。

use blitz_design::{MValueObject, M不変Data};

use crate::変える手Kind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 動機の生成Error {
    #[error("同じ手「{種類}」が2回以上書かれている")]
    同じ手が重なっている {
        種類: 変える手Kind,
    },
}

impl M不変Data for 動機の生成Error {}
impl MValueObject for 動機の生成Error {}
