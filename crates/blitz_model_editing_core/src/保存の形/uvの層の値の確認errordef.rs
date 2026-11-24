//! 保存の形から、UV の層の値を読み込めない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::{UVの位置の生成Error, 控えた形の生成Error};

/// UVの層の値の確認Errorとは、保存の形にある UV の位置や数が UV の層の条件を満たさない理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum UVの層の値の確認Error {
    /// UV の層の面の角にある UV の成分が、有限でない。
    #[error("UV の位置が使えない: {0}")]
    UVの位置が使えない(#[from] UVの位置の生成Error),
    /// UV の層の控えた形の頂点か面が、控えた形の不変条件を破っている。
    #[error("UV の層の控えた形が使えない: {0}")]
    控えた形が使えない(#[from] 控えた形の生成Error),
    /// UV の層の UV の数が、控えた形の面の角の数と違う。
    #[error("UV の層の UV の数{uvの数}が、控えた形の面の角の数{面の角の数}と違う")]
    UVの数が面の角の数と違う {
        /// 読んだ UV の数。
        uvの数: usize,
        /// 控えた形の面の角の数。
        面の角の数: usize,
    },
}

impl M不変Data for UVの層の値の確認Error {}
impl MValueObject for UVの層の値の確認Error {}
