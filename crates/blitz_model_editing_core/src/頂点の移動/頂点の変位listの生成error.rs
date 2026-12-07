//! 頂点の変位Listの生成Error: 渡した頂点と変位の組の列が、頂点の変位Listとして使えない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::頂点の識別子;

/// 頂点の変位Listの生成Errorとは、渡した頂点と変位の組の列が、頂点の変位Listとして使えない理由のことである。同じ頂点を2回動かさず、変位は有限である。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 頂点の変位Listの生成Error {
    /// 同じ頂点を2回動かしている。
    #[error("同じ頂点を2回動かしている: {頂点:?}")]
    頂点が重なっている {
        /// 重なった頂点の識別子。
        頂点: 頂点の識別子,
    },
    /// 変位の成分が有限でない。
    #[error("頂点{頂点:?}の変位が有限でない")]
    変位が有限でない {
        /// 有限でない変位を持つ頂点の識別子。
        頂点: 頂点の識別子,
    },
}

impl M不変Data for 頂点の変位Listの生成Error {}
impl MValueObject for 頂点の変位Listの生成Error {}
