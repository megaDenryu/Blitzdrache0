//! 辺の両端の生成Error: 渡した2つの頂点の識別子が、辺の両端として使えない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::頂点の識別子;

/// 辺の両端の生成Errorとは、渡した2つの頂点の識別子が、辺の両端として使えない理由のことである。辺は異なる2つの頂点を結ぶ。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 辺の両端の生成Error {
    /// 両端が同じ頂点である。
    #[error("辺の両端が同じ頂点である: {頂点:?}")]
    両端が同じ頂点 {
        /// 両端に指定した頂点の識別子。
        頂点: 頂点の識別子,
    },
}

impl M不変Data for 辺の両端の生成Error {}
impl MValueObject for 辺の両端の生成Error {}
