//! 元の形の層の保存の形。基本形(箱・円柱・球・平面)ごとの選択肢を持つ。

use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 円柱素データ, 平面素データ, 球素データ, 箱素データ};
use crate::元の形の層;

#[derive(Serialize, Deserialize)]
pub(super) enum 元の形の層素データ {
    箱(箱素データ),
    円柱(円柱素データ),
    球(球素データ),
    平面(平面素データ),
}

impl 元の形の層素データ {
    pub(super) fn from元の形の層(層: &元の形の層) -> Self {
        match 層 {
            元の形の層::箱(寸法) => Self::箱(箱素データ::from箱の寸法(寸法)),
            元の形の層::円柱(寸法) => Self::円柱(円柱素データ::from円柱の寸法(寸法)),
            元の形の層::球(寸法) => Self::球(球素データ::from球の寸法(寸法)),
            元の形の層::平面(寸法) => Self::平面(平面素データ::from平面の寸法(寸法)),
        }
    }

    pub(super) fn try_into元の形の層(self) -> Result<元の形の層, モデルの値の確認Error> {
        match self {
            Self::箱(箱) => Ok(元の形の層::箱(箱.try_into箱の寸法()?)),
            Self::円柱(円柱) => Ok(元の形の層::円柱(円柱.try_into円柱の寸法()?)),
            Self::球(球) => Ok(元の形の層::球(球.try_into球の寸法()?)),
            Self::平面(平面) => Ok(元の形の層::平面(平面.try_into平面の寸法()?)),
        }
    }
}
