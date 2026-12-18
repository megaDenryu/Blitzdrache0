//! @explain 控えた形の頂点の保存の形。識別子を由来の表の番号で、位置を3成分で持つ。

use blitz_design::MEntity;
use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 三成分素データ, 由来の表の書き手, 読んだ由来の表};
use crate::メッシュの頂点;

#[derive(Serialize, Deserialize)]
pub(super) struct 控えた形の頂点素データ {
    識別子: u32,
    位置: 三成分素データ,
}

impl 控えた形の頂点素データ {
    pub(super) fn fromメッシュの頂点(頂点: &メッシュの頂点, 書き手: &mut 由来の表の書き手) -> Self {
        Self {
            識別子: 書き手.頂点の番号(頂点.識別子()),
            位置: 三成分素データ::from位置(頂点.位置()),
        }
    }

    pub(super) fn try_toメッシュの頂点(&self, 表: &読んだ由来の表) -> Result<メッシュの頂点, モデルの値の確認Error> {
        Ok(メッシュの頂点::from識別子と位置(表.try_頂点の識別子(self.識別子)?, self.位置.try_to位置()?))
    }
}
