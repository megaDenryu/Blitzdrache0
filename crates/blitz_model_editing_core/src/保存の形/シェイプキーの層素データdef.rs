//! 控えの形を層内で共有するシェイプキーの保存形式。
use super::{モデルの値の確認Error, 三成分素データ, 控えた形素データdef::控えた形素データ, 由来の表の書き手, 読んだ由来の表};
use crate::シェイプキーの層の形::編集時の控え;
use crate::{シェイプキー, シェイプキーの名前, シェイプキーの層, シェイプキーの強さ, シェイプキーの識別子};
use blitz_design::MEntity;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Serialize, Deserialize)]
pub(super) struct シェイプキーの層素データ {
    次の番号: u32,
    形の表: Vec<控えた形素データ>,
    キーlist: Vec<シェイプキー素データ>,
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
    表番号: usize,
    変位list: Vec<三成分素データ>,
}
impl シェイプキーの層素データ {
    pub(super) fn from層(層: &シェイプキーの層, 書き手: &mut 由来の表の書き手) -> Self {
        let mut 形の表 = Vec::new();
        let mut 番号map = HashMap::new();
        let キーlist = 層
            .iterシェイプキー()
            .map(|キー| {
                let 控え = キー.控え.as_ref().map(|控え| {
                    let 表番号 = *番号map.entry(Arc::as_ptr(控え.形())).or_insert_with(|| {
                        let 番号 = 形の表.len();
                        形の表.push(控えた形素データ::from形(控え.形(), 書き手));
                        番号
                    });
                    編集時の控え素データ {
                        表番号,
                        変位list: 控え.変位list().iter().copied().map(三成分素データ::from変位).collect(),
                    }
                });
                シェイプキー素データ {
                    番号: キー.識別子().番号(),
                    名前: キー.名前().文字列().to_owned(),
                    強さ: キー.強さ().値(),
                    控え,
                }
            })
            .collect();
        Self {
            次の番号: 層.次に足すシェイプキーの識別子().番号(),
            形の表,
            キーlist,
        }
    }
    pub(super) fn try_to層(&self, 表: &読んだ由来の表) -> Result<シェイプキーの層, モデルの値の確認Error> {
        let 形list = self.形の表.iter().map(|形| 形.try_to形(表).map(Arc::new)).collect::<Result<Vec<_>, _>>()?;
        let mut キーlist = Vec::with_capacity(self.キーlist.len());
        for キー in &self.キーlist {
            let 控え = if let Some(控え) = &キー.控え {
                let 形 = 形list.get(控え.表番号).ok_or(モデルの値の確認Error::キーの形の表番号が範囲外)?;
                let 変位list = 控え.変位list.iter().map(三成分素データ::try_to変位).collect::<Result<Vec<_>, _>>()?;
                Some(編集時の控え::try_from形と変位list(Arc::clone(形), 変位list)?)
            } else {
                None
            };
            キーlist.push(シェイプキー {
                識別子: シェイプキーの識別子::from番号(キー.番号),
                名前: シェイプキーの名前::try_from文字列(&キー.名前)?,
                強さ: シェイプキーの強さ::try_from値(キー.強さ)?,
                控え,
            });
        }
        Ok(シェイプキーの層::try_from次の識別子とキーlist(シェイプキーの識別子::from番号(self.次の番号), キーlist)?)
    }
}
