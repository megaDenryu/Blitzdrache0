//! @explain 平面の頂点の位置の保存の形。x と z の既約分数で持つ。

use serde::{Deserialize, Serialize};

use super::既約分数素データdef::既約分数素データ;
use crate::{モデルの値の確認Error, 平面の頂点の位置};

#[derive(Serialize, Deserialize)]
pub(crate) struct 平面の頂点の位置素データ {
    x: 既約分数素データ,
    z: 既約分数素データ,
}

impl 平面の頂点の位置素データ {
    pub(crate) fn from平面の頂点の位置(位置: 平面の頂点の位置) -> Self {
        Self {
            x: 既約分数素データ::from既約分数(位置.x()),
            z: 既約分数素データ::from既約分数(位置.z()),
        }
    }

    pub(crate) fn try_into平面の頂点の位置(self) -> Result<平面の頂点の位置, モデルの値の確認Error> {
        Ok(平面の頂点の位置::from2軸の比(self.x.try_into既約分数()?, self.z.try_into既約分数()?))
    }
}
