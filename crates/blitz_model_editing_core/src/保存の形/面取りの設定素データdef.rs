//! 面取りの設定の保存の形。幅をメートルの数値で持つ。

use blitz_math::メートル;
use serde::{Deserialize, Serialize};

use super::モデルの値の確認Error;
use crate::面取りの設定;

#[derive(Serialize, Deserialize)]
pub(super) struct 面取りの設定素データ {
    幅: f32,
}

impl 面取りの設定素データ {
    pub(super) fn from面取りの設定(設定: &面取りの設定) -> Self {
        Self { 幅: 設定.幅().値() }
    }

    // 幅が有限か、面取りの設定の範囲の中かを検めて、面取りの設定を作る。
    pub(super) fn try_to面取りの設定(&self) -> Result<面取りの設定, モデルの値の確認Error> {
        Ok(面取りの設定::try_from幅(メートル::try_new(self.幅)?)?)
    }
}
