//! 形の材料の組み立て: 形の下書き(名前と仕上がったメッシュ)に、材質の材料の番号と、v を反転した面の角の UV と、位置の型を付けて、形の材料にする。

use std::collections::HashMap;

use blitz_math::{ローカル, 位置};
use blitz_model_editing_core::{UVの位置, 面の角のUV};
use blitz_prefab_editing_core::形の名前;
use gltf::Material;

use crate::{シーンの取り込みError, メッシュのreadError, 三角形, 仕上がったメッシュ, 形の材料, 材質と画像の収集器, 材質の材料, 材質の材料の番号, 画像の材料, 知らせの収集器};

/// 形の材料の組み立てとは、glTF の材質の列と、材質と画像の収集器を持ち、形の下書きを形の材料にする可変の作業用の値のことである。形を組み立てる順に、材質は初めて使われた順に集まる。
pub(crate) struct 形の材料の組み立て<'a> {
    材質list: Vec<Material<'a>>,
    収集器: 材質と画像の収集器<'a>,
}

impl<'a> 形の材料の組み立て<'a> {
    /// glTF の材質の列と、材質と画像の収集器から作る。
    pub(crate) fn from材質と収集器(材質list: Vec<Material<'a>>, 収集器: 材質と画像の収集器<'a>) -> Self {
        Self { 材質list, 収集器 }
    }

    /// 形の下書きを形の材料にする。面の材質は、初めて使われた順に材質の材料にする。
    pub(crate) fn try_組み立てる(&mut self, 名前: 形の名前, メッシュ: &仕上がったメッシュ, 収集器: &mut 知らせの収集器) -> Result<形の材料, シーンの取り込みError> {
        let 位置list = メッシュ
            .位置list()
            .iter()
            .map(|成分| 位置::<ローカル>::try_from_xyz配列(*成分))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| メッシュのreadError::位置が有限でない {
                メッシュ名: 名前.文字列().to_owned()
            })?;
        let 面list = メッシュ.面list().iter().map(|添字| 三角形::from頂点の添字(*添字)).collect();
        let 角のuvlist = 角のuvlistを作る(メッシュ.角のuvlist());
        let 面の材質list = self.try_面の材質を割り当てる(メッシュ.面の材質list(), 収集器)?;
        Ok(形の材料::from材料(名前, 位置list, 面list, 角のuvlist, 面の材質list))
    }

    // 面ごとの glTF の材質の番号を、材質の材料の番号にする。割り当てた面が1つも無ければ None を返す。
    fn try_面の材質を割り当てる(&mut self, 面の材質list: &[Option<usize>], 収集器: &mut 知らせの収集器) -> Result<Option<Vec<Option<材質の材料の番号>>>, シーンの取り込みError> {
        let mut 割り当てmap: HashMap<usize, Option<材質の材料の番号>> = HashMap::new();
        let mut 割り当てlist = Vec::with_capacity(面の材質list.len());
        for gltfの材質の番号 in 面の材質list {
            let 番号 = match gltfの材質の番号 {
                None => None,
                Some(番号) => match 割り当てmap.get(番号) {
                    Some(割り当て) => *割り当て,
                    None => {
                        let 割り当て = match self.材質list.get(*番号) {
                            Some(材質) => self.収集器.try_材質の番号を割り当てる(材質, 収集器)?,
                            None => None,
                        };
                        割り当てmap.insert(*番号, 割り当て);
                        割り当て
                    }
                },
            };
            割り当てlist.push(番号);
        }
        Ok(割り当てlist.iter().any(Option::is_some).then_some(割り当てlist))
    }

    /// 集めた材質の材料の列と、画像の材料の列を返す。
    pub(crate) fn into材質と画像の列(self) -> (Vec<材質の材料>, Vec<画像の材料>) {
        self.収集器.into列()
    }
}

// 面の角ごとの UV を、v を 1 − v にして、面の角の UV の列にする。UV が1つも置かれていなければ None を返す。
fn 角のuvlistを作る(角のuvlist: &[[Option<[f32; 2]>; 3]]) -> Option<Vec<面の角のUV>> {
    if 角のuvlist.iter().flatten().all(Option::is_none) {
        return None;
    }
    Some(
        角のuvlist
            .iter()
            .flatten()
            .map(|角| 角.and_then(|[u, v]| UVの位置::try_from成分(u, 1.0 - v).ok()).map_or(面の角のUV::未設定, 面の角のUV::置いた))
            .collect(),
    )
}
