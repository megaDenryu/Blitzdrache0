//! 保存の形から、シェイプキーの層の値を読み込めない理由。

use blitz_design::{MValueObject, M不変Data};

/// シェイプキーの層の値の確認Errorとは、保存の形からシェイプキーの層の値を読み込めない理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum シェイプキーの層の値の確認Error {
    /// シェイプキーの列と次の番号から層を作れない。
    #[error(transparent)]
    シェイプキーの層が使えない(#[from] crate::シェイプキーの層の生成Error),
    /// シェイプキーの層の控えた形の頂点か面が、控えた形の不変条件を破っている。
    #[error("シェイプキーの層の控えた形が使えない: {0}")]
    控えた形が使えない(#[from] crate::控えた形の生成Error),
    /// 控えが指す控えた形の番号が、形の表の範囲外にある。
    #[error("シェイプキーの形の番号が範囲外")]
    シェイプキーの形の番号が範囲外,
    /// シェイプキーの編集時の控えを作れない。
    #[error(transparent)]
    シェイプキーの控えが使えない(#[from] crate::編集時の控えの生成Error),
    /// シェイプキーの名前を生成できない。
    #[error(transparent)]
    シェイプキーの名前が使えない(#[from] crate::シェイプキーの名前の生成Error),
    /// シェイプキーの強さを生成できない。
    #[error(transparent)]
    シェイプキーの強さが使えない(#[from] crate::シェイプキーの強さの生成Error),
}

impl M不変Data for シェイプキーの層の値の確認Error {}
impl MValueObject for シェイプキーの層の値の確認Error {}
