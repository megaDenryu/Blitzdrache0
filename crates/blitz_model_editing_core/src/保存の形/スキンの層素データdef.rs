//! @explain スキンの層の保存の形。控えた形の頂点と面、および頂点ごとのウェイトを頂点の順で持つ。

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::{
    スキンの層の値の確認Error, モデルの値の確認Error, 控えた形の頂点素データdef::控えた形の頂点素データ, 控えた面素データ, 由来の表の書き手, 読んだ由来の表, 頂点のスキンウェイト素データdef::頂点のスキンウェイト素データ
};
use crate::スキンの層;
use crate::属性の層の形::{スキンウェイトの控え, 控えた形};

#[derive(Serialize, Deserialize)]
pub(super) struct スキンの層素データ {
    頂点list: Vec<控えた形の頂点素データ>,
    面list: Vec<控えた面素データ>,
    ウェイトlist: Vec<頂点のスキンウェイト素データ>,
}

impl スキンの層素データ {
    pub(super) fn fromスキンの層(層: &スキンの層, 書き手: &mut 由来の表の書き手) -> Self {
        let 控え = 層.控え();
        Self {
            頂点list: 控え.形().頂点list().iter().map(|頂点| 控えた形の頂点素データ::fromメッシュの頂点(頂点, 書き手)).collect(),
            面list: 控え.形().面list().iter().map(|面| 控えた面素データ::from控えた面(面, 書き手)).collect(),
            ウェイトlist: 控え.ウェイトlist().iter().map(頂点のスキンウェイト素データ::from頂点のスキンウェイト).collect(),
        }
    }

    pub(super) fn try_toスキンの層(&self, 表: &読んだ由来の表) -> Result<スキンの層, モデルの値の確認Error> {
        let 頂点list = self.頂点list.iter().map(|頂点| 頂点.try_toメッシュの頂点(表)).collect::<Result<Vec<_>, _>>()?;
        let 面list = self.面list.iter().map(|面| 面.try_to控えた面(表)).collect::<Result<Vec<_>, _>>()?;
        let 形 = 控えた形::try_from頂点と面(頂点list, 面list).map_err(スキンの層の値の確認Error::from)?;
        let ウェイトlist = self.ウェイトlist.iter().map(頂点のスキンウェイト素データ::try_to頂点のスキンウェイト).collect::<Result<Vec<_>, _>>()?;
        let 控え = スキンウェイトの控え::try_from形とウェイトlist(Arc::new(形), ウェイトlist).map_err(スキンの層の値の確認Error::from)?;
        Ok(スキンの層::from控え(控え))
    }
}
