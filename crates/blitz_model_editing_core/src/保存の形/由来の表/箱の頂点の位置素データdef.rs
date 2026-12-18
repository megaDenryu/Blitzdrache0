//! @explain 箱の頂点の位置の保存の形。x・y・z の軸ごとの既約分数で持つ。

use serde::{Deserialize, Serialize};

use super::既約分数素データdef::既約分数素データ;
use crate::{モデルの値の確認Error, 箱の頂点の位置};

#[derive(Serialize, Deserialize)]
pub(crate) struct 箱の頂点の位置素データ {
    x: 既約分数素データ,
    y: 既約分数素データ,
    z: 既約分数素データ,
}

impl 箱の頂点の位置素データ {
    pub(crate) fn from箱の頂点の位置(位置: 箱の頂点の位置) -> Self {
        Self {
            x: 既約分数素データ::from既約分数(位置.x()),
            y: 既約分数素データ::from既約分数(位置.y()),
            z: 既約分数素データ::from既約分数(位置.z()),
        }
    }

    pub(crate) fn try_into箱の頂点の位置(self) -> Result<箱の頂点の位置, モデルの値の確認Error> {
        Ok(箱の頂点の位置::from3軸の比(self.x.try_into既約分数()?, self.y.try_into既約分数()?, self.z.try_into既約分数()?))
    }
}
