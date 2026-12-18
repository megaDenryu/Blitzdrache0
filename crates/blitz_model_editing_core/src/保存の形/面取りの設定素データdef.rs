//! @explain 面取りの設定の保存の形。幅をメートルの数値で、分割数を整数で持つ。

use blitz_math::メートル;
use serde::{Deserialize, Serialize};

use super::モデルの値の確認Error;
use crate::面取りの設定;

#[derive(Serialize, Deserialize)]
pub(super) struct 面取りの設定素データ {
    幅: f32,
    分割数: u32,
}

impl 面取りの設定素データ {
    pub(super) fn from面取りの設定(設定: &面取りの設定) -> Self {
        Self {
            幅: 設定.幅().値(),
            分割数: u32::from(設定.分割数().数()),
        }
    }

    // @contract @explain 幅が有限か、幅と分割数が面取りの設定の範囲内かを確認して、面取りの設定を作る。
    pub(super) fn try_to面取りの設定(&self) -> Result<面取りの設定, モデルの値の確認Error> {
        Ok(面取りの設定::try_from幅と分割数(メートル::try_new(self.幅)?, self.分割数)?)
    }
}
