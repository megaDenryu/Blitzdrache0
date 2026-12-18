//! @explain 頂点のスキンウェイトの保存の形。割り当て無しか、骨の重みの組の列を持つ。

use serde::{Deserialize, Serialize};

use super::{スキンの層の値の確認Error, モデルの値の確認Error, 骨の重みの組素データdef::骨の重みの組素データ};
use crate::{スキンウェイト, 頂点のスキンウェイト};

#[derive(Serialize, Deserialize)]
pub(super) enum 頂点のスキンウェイト素データ {
    割り当て無し,
    割り当てた(Vec<骨の重みの組素データ>),
}

impl 頂点のスキンウェイト素データ {
    pub(super) fn from頂点のスキンウェイト(ウェイト: &頂点のスキンウェイト) -> Self {
        match ウェイト {
            頂点のスキンウェイト::割り当て無し => Self::割り当て無し,
            頂点のスキンウェイト::割り当てあり(ウェイト) => Self::割り当てた(ウェイト.組list().iter().map(骨の重みの組素データ::from骨の重みの組).collect()),
        }
    }

    pub(super) fn try_to頂点のスキンウェイト(&self) -> Result<頂点のスキンウェイト, モデルの値の確認Error> {
        match self {
            Self::割り当て無し => Ok(頂点のスキンウェイト::割り当て無し),
            Self::割り当てた(組list) => {
                let 組list = 組list.iter().map(骨の重みの組素データ::try_to骨の重みの組).collect::<Result<Vec<_>, _>>()?;
                Ok(頂点のスキンウェイト::割り当てあり(スキンウェイト::try_from和が1の組list(組list).map_err(スキンの層の値の確認Error::from)?))
            }
        }
    }
}
