//! 記録した面の保存の形。面の識別子と角の頂点の識別子を、由来の表の番号で持つ。

use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 由来の表の書き手, 読んだ由来の表};
use crate::記録した面;

#[derive(Serialize, Deserialize)]
pub(super) struct 記録した面素データ {
    識別子: u32,
    角の頂点list: Vec<u32>,
}

impl 記録した面素データ {
    pub(super) fn from記録した面(面: &記録した面, 書き手: &mut 由来の表の書き手) -> Self {
        Self {
            識別子: 書き手.面の番号(面.識別子()),
            角の頂点list: 面.角の頂点list().iter().map(|角| 書き手.頂点の番号(角)).collect(),
        }
    }

    // 識別子の番号が面の行を指し、角の番号が頂点の行を指すかを確認して、記録した面を作る。
    pub(super) fn try_to記録した面(&self, 表: &読んだ由来の表) -> Result<記録した面, モデルの値の確認Error> {
        let 角の頂点list = self.角の頂点list.iter().map(|番号| 表.try_頂点の識別子(*番号)).collect::<Result<Vec<_>, _>>()?;
        Ok(記録した面::from識別子と角の頂点(表.try_面の識別子(self.識別子)?, 角の頂点list))
    }
}
