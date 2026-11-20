//! スキンの層の保存の形。記録した形の頂点と面と、頂点の順のウェイトを持つ。

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::{
    モデルの値の確認Error, 由来の表の書き手, 記録した形の頂点素データdef::記録した形の頂点素データ, 記録した面素データ, 読んだ由来の表, 頂点のスキンウェイト素データdef::頂点のスキンウェイト素データ
};
use crate::スキンの層;
use crate::属性の層の形::{スキンウェイトの記録, 記録した形};

#[derive(Serialize, Deserialize)]
pub(super) struct スキンの層素データ {
    頂点list: Vec<記録した形の頂点素データ>,
    面list: Vec<記録した面素データ>,
    ウェイトlist: Vec<頂点のスキンウェイト素データ>,
}

impl スキンの層素データ {
    pub(super) fn fromスキンの層(層: &スキンの層, 書き手: &mut 由来の表の書き手) -> Self {
        let 記録 = 層.記録();
        Self {
            頂点list: 記録.形().頂点list().iter().map(|頂点| 記録した形の頂点素データ::fromメッシュの頂点(頂点, 書き手)).collect(),
            面list: 記録.形().面list().iter().map(|面| 記録した面素データ::from記録した面(面, 書き手)).collect(),
            ウェイトlist: 記録.ウェイトlist().iter().map(頂点のスキンウェイト素データ::from頂点のスキンウェイト).collect(),
        }
    }

    pub(super) fn try_toスキンの層(&self, 表: &読んだ由来の表) -> Result<スキンの層, モデルの値の確認Error> {
        let 頂点list = self.頂点list.iter().map(|頂点| 頂点.try_toメッシュの頂点(表)).collect::<Result<Vec<_>, _>>()?;
        let 面list = self.面list.iter().map(|面| 面.try_to記録した面(表)).collect::<Result<Vec<_>, _>>()?;
        let 形 = 記録した形::try_from頂点と面(頂点list, 面list)?;
        let ウェイトlist = self.ウェイトlist.iter().map(頂点のスキンウェイト素データ::try_to頂点のスキンウェイト).collect::<Result<Vec<_>, _>>()?;
        let 記録 = スキンウェイトの記録::try_from形とウェイトlist(Arc::new(形), ウェイトlist)?;
        Ok(スキンの層::from記録(記録))
    }
}
