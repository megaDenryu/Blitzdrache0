//! @explain UVの層の生成Error: 控えた形と UV の列が、UV の層の不変条件を破っている理由。

use blitz_design::{MValueObject, M不変Data};

// @explain UVの層の生成Errorとは、渡した控えた形と UV の列から、UV の層を作れない理由のことである。UV の数は、形の面の角の数に等しい。保存の形から読むときに使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(crate) enum UVの層の生成Error {
    #[error("UV の数{uvの数}が、控えた形の面の角の数{面の角の数}と違う")]
    UVの数が面の角の数と違う { uvの数: usize, 面の角の数: usize },
}

impl M不変Data for UVの層の生成Error {}
impl MValueObject for UVの層の生成Error {}
