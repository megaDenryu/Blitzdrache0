//! @explain 骨の重みの組の保存の形。骨の識別子の番号と、重みの実数を持つ。

use serde::{Deserialize, Serialize};

use super::{スキンの層の値の確認Error, モデルの値の確認Error};
use crate::{スキンの重み, 骨の識別子, 骨の重みの組};

#[derive(Serialize, Deserialize)]
pub(super) struct 骨の重みの組素データ {
    骨: u32,
    重み: f32,
}

impl 骨の重みの組素データ {
    pub(super) fn from骨の重みの組(組: &骨の重みの組) -> Self {
        Self {
            骨: 組.骨().番号(), 重み: 組.重み().値()
        }
    }

    pub(super) fn try_to骨の重みの組(&self) -> Result<骨の重みの組, モデルの値の確認Error> {
        Ok(骨の重みの組::from骨と重み(骨の識別子::from番号(self.骨), スキンの重み::try_from実数(self.重み).map_err(スキンの層の値の確認Error::from)?))
    }
}
