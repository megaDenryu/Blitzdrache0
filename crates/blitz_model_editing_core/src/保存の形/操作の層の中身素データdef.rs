//! 操作の層の中身の保存の形。判断4の4種類の枠のうち、第1段は単独の操作だけである。

use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 単独の操作素データ};
use crate::操作の層の中身;

#[derive(Serialize, Deserialize)]
pub(super) enum 操作の層の中身素データ {
    単独の操作(単独の操作素データ),
}

impl 操作の層の中身素データ {
    pub(super) fn from操作の層の中身(中身: &操作の層の中身) -> Self {
        match 中身 {
            操作の層の中身::単独の操作(操作) => Self::単独の操作(単独の操作素データ::from単独の操作(操作)),
        }
    }

    pub(super) fn try_into操作の層の中身(self) -> Result<操作の層の中身, モデルの値の確認Error> {
        match self {
            Self::単独の操作(操作) => Ok(操作の層の中身::単独の操作(操作.try_into単独の操作()?)),
        }
    }
}
