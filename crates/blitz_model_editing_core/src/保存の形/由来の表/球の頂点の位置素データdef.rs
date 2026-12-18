//! @explain 球の頂点の位置の保存の形。南の極と北の極と、経度の比と緯度の比の格子の点で持つ。

use serde::{Deserialize, Serialize};

use super::周の比素データdef::周の比素データ;
use super::既約分数素データdef::既約分数素データ;
use crate::{モデルの値の確認Error, 球の格子の点, 球の頂点の位置};

#[derive(Serialize, Deserialize)]
pub(crate) enum 球の頂点の位置素データ {
    南の極,
    北の極,
    格子の点 { 経度の比: 周の比素データ, 緯度の比: 既約分数素データ },
}

impl 球の頂点の位置素データ {
    pub(crate) fn from球の頂点の位置(位置: 球の頂点の位置) -> Self {
        match 位置 {
            球の頂点の位置::南の極 => Self::南の極,
            球の頂点の位置::北の極 => Self::北の極,
            球の頂点の位置::格子の点(格子の点) => Self::格子の点 {
                経度の比: 周の比素データ::from周の比(格子の点.経度の比()),
                緯度の比: 既約分数素データ::from既約分数(格子の点.緯度の比()),
            },
        }
    }

    // @contract @explain 格子の点の緯度の比は0と1の間(端を含まない)なので、0と1は極として書かれている場合にだけ許す。
    pub(crate) fn try_into球の頂点の位置(self) -> Result<球の頂点の位置, モデルの値の確認Error> {
        match self {
            Self::南の極 => Ok(球の頂点の位置::南の極),
            Self::北の極 => Ok(球の頂点の位置::北の極),
            Self::格子の点 { 経度の比, 緯度の比 } => {
                let 格子の点 = 球の格子の点::try_new(経度の比.try_into周の比()?, 緯度の比.try_into既約分数()?).ok_or(モデルの値の確認Error::球の格子の点の緯度が範囲の外)?;
                Ok(球の頂点の位置::格子の点(格子の点))
            }
        }
    }
}
