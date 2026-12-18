//! @explain 控えた頂点の保存の形。頂点の識別子を由来の表の番号で、動かす前の位置と変位を3つの成分で持つ。

use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 三成分素データ, 由来の表の書き手, 読んだ由来の表};
use crate::控えた頂点;

#[derive(Serialize, Deserialize)]
pub(super) struct 控えた頂点素データ {
    識別子: u32,
    動かす前の位置: 三成分素データ,
    変位: 三成分素データ,
}

impl 控えた頂点素データ {
    pub(super) fn from控えた頂点(頂点: &控えた頂点, 書き手: &mut 由来の表の書き手) -> Self {
        Self {
            識別子: 書き手.頂点の番号(頂点.識別子()),
            動かす前の位置: 三成分素データ::from位置(頂点.動かす前の位置()),
            変位: 三成分素データ::from変位(頂点.変位()),
        }
    }

    // @explain 識別子の番号が頂点の行を指すか、位置と変位が有限かを確認して、控えた頂点を作る。
    pub(super) fn try_to控えた頂点(&self, 表: &読んだ由来の表) -> Result<控えた頂点, モデルの値の確認Error> {
        Ok(控えた頂点::from識別子と動かす前の位置と変位(
            表.try_頂点の識別子(self.識別子)?,
            self.動かす前の位置.try_to位置()?,
            self.変位.try_to変位()?,
        ))
    }
}
