//! @explain 控えた面の保存の形。面の識別子と角の頂点の識別子を、由来の表の番号で持つ。

use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 由来の表の書き手, 読んだ由来の表};
use crate::控えた面;

#[derive(Serialize, Deserialize)]
pub(super) struct 控えた面素データ {
    識別子: u32,
    角の頂点list: Vec<u32>,
}

impl 控えた面素データ {
    pub(super) fn from控えた面(面: &控えた面, 書き手: &mut 由来の表の書き手) -> Self {
        Self {
            識別子: 書き手.面の番号(面.識別子()),
            角の頂点list: 面.角の頂点list().iter().map(|角| 書き手.頂点の番号(角)).collect(),
        }
    }

    // @explain 識別子の番号が面の行を指し、角の番号が頂点の行を指し、同じ頂点を2回使っていないかを確認して、控えた面を作る。
    pub(super) fn try_to控えた面(&self, 表: &読んだ由来の表) -> Result<控えた面, モデルの値の確認Error> {
        let 角の頂点list = self.角の頂点list.iter().map(|番号| 表.try_頂点の識別子(*番号)).collect::<Result<Vec<_>, _>>()?;
        Ok(控えた面::try_from識別子と角の頂点(表.try_面の識別子(self.識別子)?, 角の頂点list)?)
    }
}
