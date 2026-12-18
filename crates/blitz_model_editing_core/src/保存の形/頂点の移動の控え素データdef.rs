//! @explain 頂点の移動の控えの保存の形。控えた頂点の列と、控えた面の列で持つ。

use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 控えた面素データ, 控えた頂点素データ, 由来の表の書き手, 読んだ由来の表};
use crate::頂点の移動の控え;

#[derive(Serialize, Deserialize)]
pub(super) struct 頂点の移動の控え素データ {
    頂点list: Vec<控えた頂点素データ>,
    面list: Vec<控えた面素データ>,
}

impl 頂点の移動の控え素データ {
    pub(super) fn from頂点の移動の控え(控え: &頂点の移動の控え, 書き手: &mut 由来の表の書き手) -> Self {
        Self {
            頂点list: 控え.頂点list().iter().map(|頂点| 控えた頂点素データ::from控えた頂点(頂点, 書き手)).collect(),
            面list: 控え.面list().iter().map(|面| 控えた面素データ::from控えた面(面, 書き手)).collect(),
        }
    }

    // @contract @explain 頂点の識別子と面の識別子に重複がないか、面の角が控えた頂点に含まれるかを、控えを作る関数で確認して、頂点の移動の控えを作る。
    pub(super) fn try_to頂点の移動の控え(&self, 表: &読んだ由来の表) -> Result<頂点の移動の控え, モデルの値の確認Error> {
        let 頂点list = self.頂点list.iter().map(|頂点| 頂点.try_to控えた頂点(表)).collect::<Result<Vec<_>, _>>()?;
        let 面list = self.面list.iter().map(|面| 面.try_to控えた面(表)).collect::<Result<Vec<_>, _>>()?;
        Ok(頂点の移動の控え::try_from頂点と面(頂点list, 面list)?)
    }
}
