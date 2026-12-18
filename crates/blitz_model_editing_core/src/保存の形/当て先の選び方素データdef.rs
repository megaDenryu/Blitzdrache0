//! @explain 当て先の選び方の保存の形。全部か、グループの名前のどちらかを持つ。

use serde::{Deserialize, Serialize};

use super::モデルの値の確認Error;
use crate::{グループの名前, 当て先の選び方};

#[derive(Serialize, Deserialize)]
pub(super) enum 当て先の選び方素データ {
    全部,
    グループ(String),
}

impl 当て先の選び方素データ {
    pub(super) fn from当て先の選び方(当て先: &当て先の選び方) -> Self {
        match 当て先 {
            当て先の選び方::全部 => Self::全部,
            当て先の選び方::グループ(名前) => Self::グループ(名前.文字列().to_owned()),
        }
    }

    // @explain グループの名前が使えるかを確認して、当て先の選び方を作る。
    pub(super) fn try_to当て先の選び方(&self) -> Result<当て先の選び方, モデルの値の確認Error> {
        match self {
            Self::全部 => Ok(当て先の選び方::全部),
            Self::グループ(名前) => Ok(当て先の選び方::グループ(グループの名前::try_from文字列(名前).map_err(モデルの値の確認Error::グループの名前が使えない)?)),
        }
    }
}
