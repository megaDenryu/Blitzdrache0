//! 保存の形からスキンの重みまたはスキンウェイトを作れない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::{スキンの重みの生成Error, スキンウェイトの生成Error};

/// スキンの層の値の確認Errorとは、保存の形からスキンの重みまたはスキンウェイトを作れない理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum スキンの層の値の確認Error {
    /// スキンの重みが、有限でないか0以上1以下の範囲外にある。
    #[error("スキンの重みが使えない: {0}")]
    スキンの重みが使えない(#[from] スキンの重みの生成Error),
    /// 骨の重みの組が、スキンウェイトの不変条件を破っている。
    #[error("スキンウェイトが使えない: {0}")]
    スキンウェイトが使えない(#[from] スキンウェイトの生成Error),
}

impl M不変Data for スキンの層の値の確認Error {}
impl MValueObject for スキンの層の値の確認Error {}
