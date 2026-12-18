//! @explain @purpose 複数のシェイプキーで共有するため、層の中で一度だけ保存する控えた形のデータ。
use super::{シェイプキーの層の値の確認Error, モデルの値の確認Error, 控えた形の頂点素データdef::控えた形の頂点素データ, 控えた面素データ, 由来の表の書き手, 読んだ由来の表};
use crate::属性の層の形::控えた形;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(super) struct 控えた形素データ {
    頂点list: Vec<控えた形の頂点素データ>,
    面list: Vec<控えた面素データ>,
}
impl 控えた形素データ {
    pub(super) fn from形(形: &控えた形, 書き手: &mut 由来の表の書き手) -> Self {
        Self {
            頂点list: 形.頂点list().iter().map(|頂点| 控えた形の頂点素データ::fromメッシュの頂点(頂点, 書き手)).collect(),
            面list: 形.面list().iter().map(|面| 控えた面素データ::from控えた面(面, 書き手)).collect(),
        }
    }
    pub(super) fn try_to形(&self, 表: &読んだ由来の表) -> Result<控えた形, モデルの値の確認Error> {
        let 頂点list = self.頂点list.iter().map(|頂点| 頂点.try_toメッシュの頂点(表)).collect::<Result<_, _>>()?;
        let 面list = self.面list.iter().map(|面| 面.try_to控えた面(表)).collect::<Result<_, _>>()?;
        Ok(控えた形::try_from頂点と面(頂点list, 面list).map_err(シェイプキーの層の値の確認Error::from)?)
    }
}
