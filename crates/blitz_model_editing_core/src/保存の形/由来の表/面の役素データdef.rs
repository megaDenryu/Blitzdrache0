//! 面の役の保存の形。選択肢ごとの名前をキーにして保存する。

use serde::{Deserialize, Serialize};

use super::箱の面のマス目素データdef::箱の面のマス目素データ;
use crate::{モデルの値の確認Error, 面の役};

#[derive(Serialize, Deserialize)]
pub(crate) enum 面の役素データ {
    箱の面のマス目(箱の面のマス目素データ),
    鏡の像,
    押し出しの側面,
    面取りの面,
    面取りの角の面,
}

impl 面の役素データ {
    pub(crate) fn from面の役(役: &面の役) -> Self {
        match 役 {
            面の役::箱の面のマス目(マス目) => Self::箱の面のマス目(箱の面のマス目素データ::from箱の面のマス目(*マス目)),
            面の役::鏡の像 => Self::鏡の像,
            面の役::押し出しの側面 => Self::押し出しの側面,
            面の役::面取りの面 => Self::面取りの面,
            面の役::面取りの角の面 => Self::面取りの角の面,
        }
    }

    pub(crate) fn try_into面の役(self) -> Result<面の役, モデルの値の確認Error> {
        match self {
            Self::箱の面のマス目(マス目) => Ok(面の役::箱の面のマス目(マス目.try_into箱の面のマス目()?)),
            Self::鏡の像 => Ok(面の役::鏡の像),
            Self::押し出しの側面 => Ok(面の役::押し出しの側面),
            Self::面取りの面 => Ok(面の役::面取りの面),
            Self::面取りの角の面 => Ok(面の役::面取りの角の面),
        }
    }
}
