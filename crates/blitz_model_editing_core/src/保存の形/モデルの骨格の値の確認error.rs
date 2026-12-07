//! 保存の形から骨の配置またはモデルの骨格を作れない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::{モデルの骨格の生成Error, 骨の配置の生成Error};

/// モデルの骨格の値の確認Errorとは、保存の形から骨の配置またはモデルの骨格を作れない理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum モデルの骨格の値の確認Error {
    /// 骨の根・先・横の向きが、骨の配置の不変条件を破っている。
    #[error("骨の配置が使えない: {0}")]
    骨の配置が使えない(#[from] 骨の配置の生成Error),
    /// 骨の列と次に発行する骨の識別子が、モデルの骨格の不変条件を破っている。
    #[error("骨格が使えない: {0}")]
    モデルの骨格が使えない(#[from] モデルの骨格の生成Error),
}

impl M不変Data for モデルの骨格の値の確認Error {}
impl MValueObject for モデルの骨格の値の確認Error {}
