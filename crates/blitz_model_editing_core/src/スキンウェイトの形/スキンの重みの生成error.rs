//! スキンの重みの生成Error: 渡した実数が、スキンの重みとして使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// スキンの重みの生成Errorとは、渡した実数が、スキンの重みとして使えない理由のことである。スキンの重みは、0 以上 1 以下の有限の実数である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum スキンの重みの生成Error {
    /// 有限の実数でない。
    #[error("スキンの重みが有限の実数でない")]
    有限でない,
    /// 0 以上 1 以下の範囲外にある。
    #[error("スキンの重みが 0 以上 1 以下の範囲外にある")]
    範囲の外,
}

impl M不変Data for スキンの重みの生成Error {}
impl MValueObject for スキンの重みの生成Error {}
