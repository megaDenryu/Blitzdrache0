//! 頂点の役の保存の形。選択肢ごとの名前をキーにして保存する。

use serde::{Deserialize, Serialize};

use super::箱の頂点の位置素データdef::箱の頂点の位置素データ;
use crate::{モデルの値の確認Error, 頂点の役};

#[derive(Serialize, Deserialize)]
pub(crate) enum 頂点の役素データ {
    箱の頂点(箱の頂点の位置素データ),
    鏡の像,
    押し出しの根元,
    面取りの頂点,
}

impl 頂点の役素データ {
    pub(crate) fn from頂点の役(役: &頂点の役) -> Self {
        match 役 {
            頂点の役::箱の頂点(位置) => Self::箱の頂点(箱の頂点の位置素データ::from箱の頂点の位置(*位置)),
            頂点の役::鏡の像 => Self::鏡の像,
            頂点の役::押し出しの根元 => Self::押し出しの根元,
            頂点の役::面取りの頂点 => Self::面取りの頂点,
        }
    }

    pub(crate) fn try_into頂点の役(self) -> Result<頂点の役, モデルの値の確認Error> {
        match self {
            Self::箱の頂点(位置) => Ok(頂点の役::箱の頂点(位置.try_into箱の頂点の位置()?)),
            Self::鏡の像 => Ok(頂点の役::鏡の像),
            Self::押し出しの根元 => Ok(頂点の役::押し出しの根元),
            Self::面取りの頂点 => Ok(頂点の役::面取りの頂点),
        }
    }
}
