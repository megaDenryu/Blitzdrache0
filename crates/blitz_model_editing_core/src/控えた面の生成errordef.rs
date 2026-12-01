//! 控えた面の生成Error: 渡した面の識別子と角の頂点の列が、控えた面として使えない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::{面の識別子, 頂点の識別子};

/// 控えた面の生成Errorとは、渡した面の識別子と角の頂点の識別子の列から、控えた面を作れない理由のことである。保存の形から読むときに、控えた面の不変条件を確認して返す。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 控えた面の生成Error {
    /// 1つの面が、同じ頂点を角に2回使っている。
    #[error("控えた面{面:?}が、同じ頂点{頂点:?}を2回使っている")]
    面が同じ頂点を2回使っている {
        /// 面の識別子。
        面: 面の識別子,
        /// 2回使われている頂点の識別子。
        頂点: 頂点の識別子,
    },
}

impl M不変Data for 控えた面の生成Error {}
impl MValueObject for 控えた面の生成Error {}
