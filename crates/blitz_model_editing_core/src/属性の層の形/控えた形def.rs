//! 控えた形: スキンウェイトや UV の控えを取った時点の、頂点の識別子と位置と、面の識別子と角の頂点の識別子の列。

use std::collections::HashSet;

use blitz_design::{MEntity, M共有される不変Data};

use super::控えた形の生成Error;
use crate::{メッシュの頂点, 位相つきのメッシュ, 控えた面};

/// 控えた形とは、スキンの層や UV の層が写し直しの控えを取った時点の、頂点(識別子と位置)の列と、面(識別子と角の頂点の識別子の列)の列のことである。
/// 下の層が変わったとき、識別子で追えない頂点を位置から写し直すために持つ。メッシュの全体を覆うので大きく、下の層が変わっていないときの塗りでは前の形を共有するため、`Arc` で持ち、`Clone` を持たない。
/// 頂点の識別子が重ならず、位置が有限で、面の識別子が重ならず、面の角が控えた頂点にあることを、作るときに確かめる。破れていれば、控えた形の生成Errorを返す。
/// 1つの面が同じ頂点を角に2回使わないことは、控えた面を保存の形から作るときに確かめ、控えた形は確かめない。メッシュから作るときは、メッシュの不変条件で保たれる。
#[derive(Debug, PartialEq, Default)]
pub(crate) struct 控えた形 {
    頂点list: Vec<メッシュの頂点>,
    面list: Vec<控えた面>,
}

impl M共有される不変Data for 控えた形 {}

impl 控えた形 {
    pub(crate) fn メッシュと同じ形か(&self, メッシュ: &位相つきのメッシュ) -> bool {
        self.頂点list() == メッシュ.頂点list()
            && self.面list().len() == メッシュ.面list().len()
            && self
                .面list()
                .iter()
                .zip(メッシュ.面list())
                .all(|(前の面, 面)| 前の面.識別子() == 面.識別子() && 前の面.角の頂点list().iter().eq(面.角list().iter().map(|角| メッシュ.頂点(*角).識別子())))
    }

    pub(crate) fn fromメッシュ(メッシュ: &位相つきのメッシュ) -> Self {
        let 面list = メッシュ.面list().iter().map(|面| 控えた面::from識別子と角の頂点(面.識別子().clone(), メッシュ.面の角の頂点の識別子list(面))).collect();
        match Self::try_from頂点と面(メッシュ.頂点list().to_vec(), 面list) {
            Ok(形) => 形,
            Err(理由) => panic!("入力のメッシュの頂点と面は、控えた形の不変条件を満たすはずである(破れたのはバグである): {理由}"),
        }
    }

    // 頂点と面を確かめて、控えた形を作る。不変条件を破っていれば、最初に見つけた理由を返す。
    pub(crate) fn try_from頂点と面(頂点list: Vec<メッシュの頂点>, 面list: Vec<控えた面>) -> Result<Self, 控えた形の生成Error> {
        let mut 頂点set = HashSet::with_capacity(頂点list.len());
        for 頂点 in &頂点list {
            if !頂点.位置().有限か() {
                return Err(控えた形の生成Error::位置が有限でない { 頂点: 頂点.識別子().clone() });
            }
            if !頂点set.insert(頂点.識別子()) {
                return Err(控えた形の生成Error::頂点が重なっている { 頂点: 頂点.識別子().clone() });
            }
        }
        let mut 面set = HashSet::with_capacity(面list.len());
        for 面 in &面list {
            if !面set.insert(面.識別子()) {
                return Err(控えた形の生成Error::面が重なっている { 面: 面.識別子().clone() });
            }
            if let Some(角) = 面.角の頂点list().iter().find(|角| !頂点set.contains(*角)) {
                return Err(控えた形の生成Error::面の角が控えた頂点に無い {
                    面: 面.識別子().clone(), 頂点: 角.clone()
                });
            }
        }
        Ok(Self { 頂点list, 面list })
    }

    // 控えた頂点の列。スキンウェイトの控えのウェイトの列と同じ順である。
    pub(crate) fn 頂点list(&self) -> &[メッシュの頂点] {
        &self.頂点list
    }

    // 控えた面の列。
    pub(crate) fn 面list(&self) -> &[控えた面] {
        &self.面list
    }
}
