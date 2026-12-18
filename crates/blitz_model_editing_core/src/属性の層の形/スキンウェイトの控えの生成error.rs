//! @explain スキンウェイトの控えの生成Error: 控えた形とウェイトの列が、スキンウェイトの控えの不変条件を破っている理由。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract スキンウェイトの控えの生成Errorとは、渡した控えた形とウェイトの列から、スキンウェイトの控えを作れない理由のことである。
/// スキンウェイトの控えは、ウェイトの数が控えた形の頂点の数に等しい。控えた形そのものの不変条件は、控えた形の生成Errorが返す。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum スキンウェイトの控えの生成Error {
    #[error("控えのウェイトの数{ウェイトの数}が、頂点の数{頂点の数}と違う")]
    ウェイトの数が頂点の数と違う {
        ウェイトの数: usize,
        頂点の数: usize,
    },
}

impl M不変Data for スキンウェイトの控えの生成Error {}
impl MValueObject for スキンウェイトの控えの生成Error {}
