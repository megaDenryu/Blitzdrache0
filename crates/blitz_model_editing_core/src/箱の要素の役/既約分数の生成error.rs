//! 既約分数の生成Error: 渡した分子と分母が、既約分数として使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// 既約分数の生成Errorとは、渡した分子と分母が、0以上1以下の既約分数として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 既約分数の生成Error {
    /// 分子が分母を超えており、分数が1を超える。
    #[error("分数は0以上1以下にする(分子{分子}が分母{分母}を超える)")]
    分子が分母を超える {
        /// 渡した分子。
        分子: u8,
        /// 渡した分母。
        分母: u8,
    },
}

impl M不変Data for 既約分数の生成Error {}
impl MValueObject for 既約分数の生成Error {}
