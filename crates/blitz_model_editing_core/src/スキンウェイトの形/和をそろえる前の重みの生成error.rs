//! 和をそろえる前の重みの生成Error: 渡した実数が、和をそろえる前の重みとして使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// 和をそろえる前の重みの生成Errorとは、渡した実数が、和をそろえる前の重みとして使えない理由のことである。和をそろえる前の重みは、0 以上の有限の実数である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 和をそろえる前の重みの生成Error {
    /// 有限の実数でない。
    #[error("和をそろえる前の重みが有限の実数でない")]
    有限でない,
    /// 0 より小さい。
    #[error("和をそろえる前の重みが負である")]
    負である,
}

impl M不変Data for 和をそろえる前の重みの生成Error {}
impl MValueObject for 和をそろえる前の重みの生成Error {}
