//! 頂点の移動の記録の保存の形。記録した頂点の列と、記録した面の列で持つ。

use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 由来の表の書き手, 記録した面素データ, 記録した頂点素データ, 読んだ由来の表};
use crate::頂点の移動の記録;

#[derive(Serialize, Deserialize)]
pub(super) struct 頂点の移動の記録素データ {
    頂点list: Vec<記録した頂点素データ>,
    面list: Vec<記録した面素データ>,
}

impl 頂点の移動の記録素データ {
    pub(super) fn from頂点の移動の記録(記録: &頂点の移動の記録, 書き手: &mut 由来の表の書き手) -> Self {
        Self {
            頂点list: 記録.頂点list().iter().map(|頂点| 記録した頂点素データ::from記録した頂点(頂点, 書き手)).collect(),
            面list: 記録.面list().iter().map(|面| 記録した面素データ::from記録した面(面, 書き手)).collect(),
        }
    }

    // 頂点の識別子と面の識別子に重複がないか、面の角が記録した頂点に含まれるかを、記録を作る関数で確認して、頂点の移動の記録を作る。
    pub(super) fn try_to頂点の移動の記録(&self, 表: &読んだ由来の表) -> Result<頂点の移動の記録, モデルの値の確認Error> {
        let 頂点list = self.頂点list.iter().map(|頂点| 頂点.try_to記録した頂点(表)).collect::<Result<Vec<_>, _>>()?;
        let 面list = self.面list.iter().map(|面| 面.try_to記録した面(表)).collect::<Result<Vec<_>, _>>()?;
        Ok(頂点の移動の記録::try_from頂点と面(頂点list, 面list)?)
    }
}
