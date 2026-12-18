//! @explain 平面のマス目の保存の形。x の区間と z の区間を、既約分数の区間で持つ。

use serde::{Deserialize, Serialize};

use super::既約分数の区間素データdef::既約分数の区間素データ;
use crate::{モデルの値の確認Error, 平面のマス目};

#[derive(Serialize, Deserialize)]
pub(crate) struct 平面のマス目素データ {
    xの区間: 既約分数の区間素データ,
    zの区間: 既約分数の区間素データ,
}

impl 平面のマス目素データ {
    pub(crate) fn from平面のマス目(マス目: 平面のマス目) -> Self {
        Self {
            xの区間: 既約分数の区間素データ::from既約分数の区間(マス目.xの区間()),
            zの区間: 既約分数の区間素データ::from既約分数の区間(マス目.zの区間()),
        }
    }

    pub(crate) fn try_into平面のマス目(self) -> Result<平面のマス目, モデルの値の確認Error> {
        Ok(平面のマス目::from2軸の区間(self.xの区間.try_into既約分数の区間()?, self.zの区間.try_into既約分数の区間()?))
    }
}
