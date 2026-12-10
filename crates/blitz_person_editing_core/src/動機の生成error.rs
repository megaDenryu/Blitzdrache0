//! 動機を作れなかったときの失敗。

use blitz_design::{MValueObject, M不変Data};

use crate::変える手Kind;

/// 動機の生成Errorとは、変える手の並びが決まりに合わず、動機を作れなかった失敗のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 動機の生成Error {
    /// 同じ種類の手が2回以上書かれている。
    #[error("同じ手「{種類}」が2回以上書かれている")]
    同じ手が重なっている {
        /// 重なった手の種類。
        種類: 変える手Kind,
    },
}

impl M不変Data for 動機の生成Error {}
impl MValueObject for 動機の生成Error {}
