//! @explain 保存の形から、シェイプキーの層の値を読み込めない理由。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum シェイプキーの層の値の確認Error {
    /// @explain シェイプキーの列と次の番号から層を作れない。
    #[error(transparent)]
    シェイプキーの層が使えない(#[from] crate::シェイプキーの層の生成Error),
    #[error("シェイプキーの層の控えた形が使えない: {0}")]
    控えた形が使えない(#[from] crate::控えた形の生成Error),
    #[error("シェイプキーの形の番号が範囲外")]
    シェイプキーの形の番号が範囲外,
    #[error(transparent)]
    シェイプキーの控えが使えない(#[from] crate::編集時の控えの生成Error),
    #[error("シェイプキーの名前が使えない: {0}")]
    シェイプキーの名前が使えない(crate::利用者が付ける名前の生成Error),
    #[error(transparent)]
    シェイプキーの強さが使えない(#[from] crate::シェイプキーの強さの生成Error),
}

impl M不変Data for シェイプキーの層の値の確認Error {}
impl MValueObject for シェイプキーの層の値の確認Error {}
