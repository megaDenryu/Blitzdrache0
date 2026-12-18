//! @explain 押し出しの設定の保存の形。距離をメートルの数値で持つ。

use blitz_math::メートル;
use serde::{Deserialize, Serialize};

use super::モデルの値の確認Error;
use crate::押し出しの設定;

#[derive(Serialize, Deserialize)]
pub(super) struct 押し出しの設定素データ {
    距離: f32,
}

impl 押し出しの設定素データ {
    pub(super) fn from押し出しの設定(設定: &押し出しの設定) -> Self {
        Self { 距離: 設定.距離().値() }
    }

    // @explain 距離が有限か、押し出しの設定の範囲内かを確認して、押し出しの設定を作る。
    pub(super) fn try_to押し出しの設定(&self) -> Result<押し出しの設定, モデルの値の確認Error> {
        Ok(押し出しの設定::try_from距離(メートル::try_new(self.距離)?)?)
    }
}
