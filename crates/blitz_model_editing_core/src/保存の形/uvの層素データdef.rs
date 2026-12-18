//! @explain @purpose @see UV の層の保存の形。控えた形の頂点と面、およびその形の面の角の並び順に並べた UV を持つ。
//! 投影の余白とマス目の並べ方は投影の計算の定数なので書かない(`_doc/設計/モデル編集の道具のUVの展開/作戦の案.md` の決め5)。

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::{
    UVの層の値の確認Error, モデルの値の確認Error, 控えた形の頂点素データdef::控えた形の頂点素データ, 控えた面素データ, 由来の表の書き手, 読んだ由来の表, 面の角のuv素データdef::面の角のUV素データ
};
use crate::UVの層;
use crate::uvの層の形::UVの層の生成Error;
use crate::属性の層の形::控えた形;

#[derive(Serialize, Deserialize)]
pub(super) struct UVの層素データ {
    頂点list: Vec<控えた形の頂点素データ>,
    面list: Vec<控えた面素データ>,
    uvlist: Vec<面の角のUV素データ>,
}

impl UVの層素データ {
    pub(super) fn from_uvの層(層: &UVの層, 書き手: &mut 由来の表の書き手) -> Self {
        Self {
            頂点list: 層.形().頂点list().iter().map(|頂点| 控えた形の頂点素データ::fromメッシュの頂点(頂点, 書き手)).collect(),
            面list: 層.形().面list().iter().map(|面| 控えた面素データ::from控えた面(面, 書き手)).collect(),
            uvlist: 層.uvlist().iter().map(面の角のUV素データ::from面の角のuv).collect(),
        }
    }

    // @explain 由来の表の番号の参照・控えた形の不変条件・UV の成分の有限性・UV の数と面の角の数の一致を確認して、UV の層を作る。値は変えない。
    pub(super) fn try_to_uvの層(&self, 表: &読んだ由来の表) -> Result<UVの層, モデルの値の確認Error> {
        let 頂点list = self.頂点list.iter().map(|頂点| 頂点.try_toメッシュの頂点(表)).collect::<Result<Vec<_>, _>>()?;
        let 面list = self.面list.iter().map(|面| 面.try_to控えた面(表)).collect::<Result<Vec<_>, _>>()?;
        let 形 = 控えた形::try_from頂点と面(頂点list, 面list).map_err(UVの層の値の確認Error::from)?;
        let uvlist = self.uvlist.iter().map(面の角のUV素データ::try_to面の角のuv).collect::<Result<Vec<_>, _>>()?;
        Ok(UVの層::try_from形とuvlist(Arc::new(形), uvlist).map_err(|理由| match 理由 {
            UVの層の生成Error::UVの数が面の角の数と違う { uvの数, 面の角の数 } => UVの層の値の確認Error::UVの数が面の角の数と違う { uvの数, 面の角の数 },
        })?)
    }
}
