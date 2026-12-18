//! @explain 控えた形を層内で共有するシェイプキーの保存の形。
use super::{シェイプキーの層の値の確認Error, モデルの値の確認Error, 三成分素データ, 控えた形素データdef::控えた形素データ, 由来の表の書き手, 読んだ由来の表};
use crate::属性の層の形::編集時の控え;
use crate::{シェイプキー, シェイプキーの名前, シェイプキーの層, シェイプキーの強さ, シェイプキーの識別子};
use blitz_design::MEntity;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Serialize, Deserialize)]
pub(super) struct シェイプキーの層素データ {
    次の番号: u32,
    #[serde(rename = "形の表")]
    控えた形list: Vec<控えた形素データ>,
    #[serde(rename = "キーlist")]
    シェイプキーlist: Vec<シェイプキー素データ>,
}
#[derive(Serialize, Deserialize)]
struct シェイプキー素データ {
    番号: u32,
    名前: String,
    強さ: f32,
    控え: Option<編集時の控え素データ>,
}
#[derive(Serialize, Deserialize)]
struct 編集時の控え素データ {
    #[serde(rename = "表番号")]
    形の番号: usize,
    変位list: Vec<三成分素データ>,
}
impl シェイプキーの層素データ {
    pub(super) fn from層(層: &シェイプキーの層, 書き手: &mut 由来の表の書き手) -> Self {
        let mut 控えた形list = Vec::new();
        let mut 形の番号map = HashMap::new();
        let シェイプキーlist = 層
            .iterシェイプキー()
            .map(|対象のシェイプキー| {
                let 控え = 対象のシェイプキー.控え().map(|控え| {
                    let 形の番号 = *形の番号map.entry(Arc::as_ptr(控え.形())).or_insert_with(|| {
                        let 番号 = 控えた形list.len();
                        控えた形list.push(控えた形素データ::from形(控え.形(), 書き手));
                        番号
                    });
                    編集時の控え素データ {
                        形の番号,
                        変位list: 控え.変位list().iter().copied().map(三成分素データ::from変位).collect(),
                    }
                });
                シェイプキー素データ {
                    番号: 対象のシェイプキー.識別子().番号(),
                    名前: 対象のシェイプキー.名前().文字列().to_owned(),
                    強さ: 対象のシェイプキー.強さ().値(),
                    控え,
                }
            })
            .collect();
        Self {
            次の番号: 層.次に足すシェイプキーの識別子().番号(),
            控えた形list,
            シェイプキーlist,
        }
    }
    pub(super) fn try_to層(&self, 表: &読んだ由来の表) -> Result<シェイプキーの層, モデルの値の確認Error> {
        let 控えた形list = self.控えた形list.iter().map(|形| 形.try_to形(表).map(Arc::new)).collect::<Result<Vec<_>, _>>()?;
        let mut シェイプキーlist = Vec::with_capacity(self.シェイプキーlist.len());
        for 対象のシェイプキー in &self.シェイプキーlist {
            let 控え = if let Some(控え) = &対象のシェイプキー.控え {
                let 形 = 控えた形list.get(控え.形の番号).ok_or(シェイプキーの層の値の確認Error::シェイプキーの形の番号が範囲外)?;
                let 変位list = 控え.変位list.iter().map(三成分素データ::try_to変位).collect::<Result<Vec<_>, _>>()?;
                Some(編集時の控え::try_from形と変位list(Arc::clone(形), 変位list).map_err(シェイプキーの層の値の確認Error::from)?)
            } else {
                None
            };
            シェイプキーlist.push(シェイプキー::from識別子と名前と強さと控え(
                シェイプキーの識別子::from番号(対象のシェイプキー.番号),
                シェイプキーの名前::try_from文字列(&対象のシェイプキー.名前).map_err(シェイプキーの層の値の確認Error::シェイプキーの名前が使えない)?,
                シェイプキーの強さ::try_from値(対象のシェイプキー.強さ).map_err(シェイプキーの層の値の確認Error::from)?,
                控え,
            ));
        }
        Ok(シェイプキーの層::try_from次の識別子とシェイプキーlist(シェイプキーの識別子::from番号(self.次の番号), シェイプキーlist).map_err(シェイプキーの層の値の確認Error::from)?)
    }
}
