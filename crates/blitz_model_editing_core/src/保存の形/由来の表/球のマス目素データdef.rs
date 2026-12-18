//! @explain 球のマス目の保存の形。経度の区間と緯度の区間を、既約分数の区間で持つ。

use serde::{Deserialize, Serialize};

use super::既約分数の区間素データdef::既約分数の区間素データ;
use crate::{モデルの値の確認Error, 球のマス目};

#[derive(Serialize, Deserialize)]
pub(crate) struct 球のマス目素データ {
    経度の区間: 既約分数の区間素データ,
    緯度の区間: 既約分数の区間素データ,
}

impl 球のマス目素データ {
    pub(crate) fn from球のマス目(マス目: 球のマス目) -> Self {
        Self {
            経度の区間: 既約分数の区間素データ::from既約分数の区間(マス目.経度の区間()),
            緯度の区間: 既約分数の区間素データ::from既約分数の区間(マス目.緯度の区間()),
        }
    }

    pub(crate) fn try_into球のマス目(self) -> Result<球のマス目, モデルの値の確認Error> {
        Ok(球のマス目::from経度の区間と緯度の区間(self.経度の区間.try_into既約分数の区間()?, self.緯度の区間.try_into既約分数の区間()?))
    }
}
