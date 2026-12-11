//! 保存の形から骨の配置を作れない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::骨の配置の生成Error;

/// モデルの骨格の値の確認Errorとは、保存の形から骨1本の配置を作れない理由のことである。骨の列がモデルの骨格の不変条件を破っていることは、骨格のファイルの保存の形が自分のエラーで持つ。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum モデルの骨格の値の確認Error {
    /// 骨の根・先・横の向きが、骨の配置の不変条件を破っている。
    #[error("骨の配置が使えない: {0}")]
    骨の配置が使えない(#[from] 骨の配置の生成Error),
}

impl M不変Data for モデルの骨格の値の確認Error {}
impl MValueObject for モデルの骨格の値の確認Error {}
