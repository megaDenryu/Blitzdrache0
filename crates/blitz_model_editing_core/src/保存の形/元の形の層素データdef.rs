//! 元の形の層の保存の形。第1段は箱だけである。

use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 箱素データ};
use crate::元の形の層;

#[derive(Serialize, Deserialize)]
pub(super) enum 元の形の層素データ {
    箱(箱素データ),
}

impl 元の形の層素データ {
    pub(super) fn from元の形の層(層: &元の形の層) -> Self {
        match 層 {
            元の形の層::箱(寸法) => Self::箱(箱素データ::from箱の寸法(寸法)),
        }
    }

    pub(super) fn try_into元の形の層(self) -> Result<元の形の層, モデルの値の確認Error> {
        match self {
            Self::箱(箱) => Ok(元の形の層::箱(箱.try_into箱の寸法()?)),
        }
    }
}
