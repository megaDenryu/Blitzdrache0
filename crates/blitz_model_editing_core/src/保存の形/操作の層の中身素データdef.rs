//! 操作の層の中身の保存の形。判断4の4種類の枠のうち、手作業の箱と単独の操作である。

use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 単独の操作素データ, 手作業の箱素データ, 由来の表の書き手, 読んだ由来の表};
use crate::操作の層の中身;

#[derive(Serialize, Deserialize)]
pub(super) enum 操作の層の中身素データ {
    手作業の箱(手作業の箱素データ),
    単独の操作(単独の操作素データ),
}

impl 操作の層の中身素データ {
    pub(super) fn from操作の層の中身(中身: &操作の層の中身, 書き手: &mut 由来の表の書き手) -> Self {
        match 中身 {
            操作の層の中身::手作業の箱(箱) => Self::手作業の箱(手作業の箱素データ::from手作業の箱(箱, 書き手)),
            操作の層の中身::単独の操作(操作) => Self::単独の操作(単独の操作素データ::from単独の操作(操作)),
        }
    }

    pub(super) fn try_into操作の層の中身(self, 表: &読んだ由来の表) -> Result<操作の層の中身, モデルの値の確認Error> {
        match self {
            Self::手作業の箱(箱) => Ok(操作の層の中身::手作業の箱(箱.try_to手作業の箱(表)?)),
            Self::単独の操作(操作) => Ok(操作の層の中身::単独の操作(操作.try_into単独の操作()?)),
        }
    }
}
