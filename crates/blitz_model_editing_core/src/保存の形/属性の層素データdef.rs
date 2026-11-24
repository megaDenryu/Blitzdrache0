//! 属性の層の保存の形。属性の種類ごとに、控えた内容を持つ。

use serde::{Deserialize, Serialize};

use super::シェイプキーの層素データdef::シェイプキーの層素データ;
use super::{スキンの層素データdef::スキンの層素データ, モデルの値の確認Error, 由来の表の書き手, 読んだ由来の表};
use crate::属性の層;

#[derive(Serialize, Deserialize)]
pub(super) enum 属性の層素データ {
    スキン(スキンの層素データ),
    シェイプキー(シェイプキーの層素データ),
}

impl 属性の層素データ {
    pub(super) fn from属性の層(層: &属性の層, 書き手: &mut 由来の表の書き手) -> Self {
        match 層 {
            属性の層::シェイプキー(層) => Self::シェイプキー(シェイプキーの層素データ::from層(層, 書き手)),
            属性の層::スキン(スキン) => Self::スキン(スキンの層素データ::fromスキンの層(スキン, 書き手)),
        }
    }

    pub(super) fn try_to属性の層(&self, 表: &読んだ由来の表) -> Result<属性の層, モデルの値の確認Error> {
        match self {
            Self::シェイプキー(層) => Ok(属性の層::シェイプキー(層.try_to層(表)?)),
            Self::スキン(スキン) => Ok(属性の層::スキン(スキン.try_toスキンの層(表)?)),
        }
    }
}
