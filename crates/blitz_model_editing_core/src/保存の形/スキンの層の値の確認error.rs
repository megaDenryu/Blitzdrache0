//! @explain 保存の形からスキンの重み・スキンウェイト・スキンの層の控えた形・スキンウェイトの控えを作れない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::{スキンの重みの生成Error, スキンウェイトの控えの生成Error, スキンウェイトの生成Error, 控えた形の生成Error};

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum スキンの層の値の確認Error {
    /// @explain スキンの重みが、有限でないか0以上1以下の範囲外にある。
    #[error("スキンの重みが使えない: {0}")]
    スキンの重みが使えない(#[from] スキンの重みの生成Error),
    #[error("スキンウェイトが使えない: {0}")]
    スキンウェイトが使えない(#[from] スキンウェイトの生成Error),
    #[error("スキンの層の控えた形が使えない: {0}")]
    控えた形が使えない(#[from] 控えた形の生成Error),
    /// @explain スキンの層のウェイトの数が控えた形の頂点の数と違うなど、スキンウェイトの控えの不変条件を破っている。
    #[error("スキンの層のスキンウェイトの控えが使えない: {0}")]
    スキンウェイトの控えが使えない(#[from] スキンウェイトの控えの生成Error),
}

impl M不変Data for スキンの層の値の確認Error {}
impl MValueObject for スキンの層の値の確認Error {}
