//! @explain 属性の層: 操作の層の中身の4つ目の枠。属性を編集し、編集の結果を持つ層の種類。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::{シェイプキーの層, シェイプキーの強さの指定, スキンの層, 材質の層};
use crate::{位相つきのメッシュ, 層の計算の結果, 層の識別子};

/// @explain @contract 属性の層とは、スキンウェイトやシェイプキーや材質のような属性を編集し、編集の結果を持つ操作の層の中身の種類のことである。積み重ねのどの段階にも差し込める。
/// 数値を変えるコマンドの対象にしない。
#[derive(Debug, Clone, PartialEq)]
pub enum 属性の層 {
    スキン(スキンの層),
    /// @explain 頂点の変位を強さに応じて合成する。
    シェイプキー(シェイプキーの層),
    材質(材質の層),
}

impl M不変Data for 属性の層 {}
impl MValueObject for 属性の層 {}

impl 属性の層 {
    // @explain 下の層の結果のメッシュへ、この属性の層を当てた結果を作る。
    pub(crate) fn apply(&self, 入力: &Arc<位相つきのメッシュ>, 層: 層の識別子, 強さの指定: シェイプキーの強さの指定) -> 層の計算の結果 {
        match self {
            Self::シェイプキー(シェイプキーの層) => シェイプキーの層.apply(入力, 強さの指定),
            Self::スキン(スキンの層) => スキンの層.apply(入力, 層),
            Self::材質(材質の層) => 材質の層.apply(入力),
        }
    }
}
