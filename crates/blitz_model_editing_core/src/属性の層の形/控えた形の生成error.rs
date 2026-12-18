//! @explain 控えた形の生成Error: 渡した頂点と面が、控えた形の不変条件を破っている理由。

use blitz_design::{MValueObject, M不変Data};

use crate::{面の識別子, 頂点の識別子};

/// @explain @contract 控えた形の生成Errorとは、渡した頂点の列と面の列から、控えた形を作れない理由のことである。
/// 控えた形は、頂点の識別子と面の識別子が重ならず、頂点の位置が有限で、面の角が控えた頂点にある。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 控えた形の生成Error {
    #[error("控えた形に同じ識別子の頂点が2つある: {頂点:?}")]
    頂点の識別子が重なっている { 頂点: 頂点の識別子 },
    #[error("控えた形の頂点{頂点:?}の位置が有限でない")]
    位置が有限でない { 頂点: 頂点の識別子 },
    #[error("控えた形に同じ識別子の面が2つある: {面:?}")]
    面の識別子が重なっている { 面: 面の識別子 },
    #[error("控えた形の面{面:?}の角{頂点:?}が、控えた形の頂点に無い")]
    面の角が控えた頂点に無い { 面: 面の識別子, 頂点: 頂点の識別子 },
}

impl M不変Data for 控えた形の生成Error {}
impl MValueObject for 控えた形の生成Error {}
