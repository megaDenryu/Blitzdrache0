//! @explain 箱の面のマス目の保存の形。向きと、面の2つの軸それぞれの既約分数の区間で持つ。

use serde::{Deserialize, Serialize};

use super::{既約分数の区間素データdef::既約分数の区間素データ, 箱の面の向き素データdef::箱の面の向き素データ};
use crate::{モデルの値の確認Error, 箱の面のマス目};

#[derive(Serialize, Deserialize)]
pub(crate) struct 箱の面のマス目素データ {
    向き: 箱の面の向き素データ,
    第1軸の区間: 既約分数の区間素データ,
    第2軸の区間: 既約分数の区間素データ,
}

impl 箱の面のマス目素データ {
    pub(crate) fn from箱の面のマス目(マス目: 箱の面のマス目) -> Self {
        Self {
            向き: 箱の面の向き素データ::from箱の面の向き(マス目.向き()),
            第1軸の区間: 既約分数の区間素データ::from既約分数の区間(マス目.第1軸の区間()),
            第2軸の区間: 既約分数の区間素データ::from既約分数の区間(マス目.第2軸の区間()),
        }
    }

    pub(crate) fn try_into箱の面のマス目(self) -> Result<箱の面のマス目, モデルの値の確認Error> {
        Ok(箱の面のマス目::from向きと第1軸の区間と第2軸の区間(
            self.向き.to箱の面の向き(),
            self.第1軸の区間.try_into既約分数の区間()?,
            self.第2軸の区間.try_into既約分数の区間()?,
        ))
    }
}
