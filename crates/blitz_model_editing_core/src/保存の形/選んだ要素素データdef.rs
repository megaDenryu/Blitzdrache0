//! @explain 選んだ要素の保存の形。頂点・辺・面を、領域ごとに由来の表の番号のリストで持つ。

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 由来の表の書き手, 読んだ由来の表, 辺の両端素データ};
use crate::選んだ要素;

#[derive(Serialize, Deserialize)]
pub(super) enum 選んだ要素素データ {
    頂点(Vec<u32>),
    辺(Vec<辺の両端素データ>),
    面(Vec<u32>),
}

impl 選んだ要素素データ {
    pub(super) fn from選んだ要素(選択: &選んだ要素, 書き手: &mut 由来の表の書き手) -> Self {
        match 選択 {
            選んだ要素::頂点(頂点set) => Self::頂点(頂点set.iter().map(|頂点| 書き手.頂点の番号(頂点)).collect()),
            選んだ要素::辺(辺set) => Self::辺(辺set.iter().map(|辺| 書き手.辺の両端を書く(辺)).collect()),
            選んだ要素::面(面set) => Self::面(面set.iter().map(|面| 書き手.面の番号(面)).collect()),
        }
    }

    // @contract @explain 番号が由来の表の対応する種類の行を指すかを確認して、選んだ要素を作る。同じ番号が重なっても、集合として1つにまとまる。
    pub(super) fn try_to選んだ要素(&self, 表: &読んだ由来の表) -> Result<選んだ要素, モデルの値の確認Error> {
        match self {
            Self::頂点(番号list) => Ok(選んだ要素::頂点(番号list.iter().map(|番号| 表.try_頂点の識別子(*番号)).collect::<Result<BTreeSet<_>, _>>()?)),
            Self::辺(両端list) => Ok(選んだ要素::辺(両端list.iter().map(|両端| 表.try_to辺の両端(両端)).collect::<Result<BTreeSet<_>, _>>()?)),
            Self::面(番号list) => Ok(選んだ要素::面(番号list.iter().map(|番号| 表.try_面の識別子(*番号)).collect::<Result<BTreeSet<_>, _>>()?)),
        }
    }
}
