//! @explain 頂点の移動の控え: 手動編集の層の「頂点を動かす」が覚える、動かした頂点と、その周りの形。

use std::collections::HashSet;

use super::{控えた頂点, 頂点の移動の控えの生成Error};
use crate::{控えた面, 頂点の識別子};
use blitz_design::{MValueObject, M不変Data};

/// @explain @purpose @rejected 頂点の移動の控えとは、手動編集の層が覚える頂点の移動の、動かした頂点と、その頂点を角に持つ面の全部と、それらの面の角の頂点の、識別子と動かす前の位置と変位のことである。
/// 下の層を変えて識別子で追えなくなった頂点を位置から写し直すには、変える前の形のうち変位が0でない範囲を覆う面と、動かさなかった周りの頂点(変位が0の頂点)が要るので、動かした頂点だけでなく周りも持つ。
/// 生成する入口は2つある。コマンドの確認の中で箱の今の結果のメッシュから作る入口と、保存の形から読むときに値を確認して作る入口である。画面側からは作れない。画面側がメッシュを渡す形にすると、コアが渡されたメッシュが正しいかを確認できないため採らない。
#[derive(Debug, Clone, PartialEq)]
pub struct 頂点の移動の控え {
    頂点list: Vec<控えた頂点>,
    面list: Vec<控えた面>,
}

impl M不変Data for 頂点の移動の控え {}
impl MValueObject for 頂点の移動の控え {}

impl 頂点の移動の控え {
    /// @explain @contract 頂点と面を確認して、頂点の移動の控えを作る。保存の形から読むときと、メッシュから作るときが使う。
    /// 頂点の識別子か面の識別子が重なっているか、位置か変位が有限でないか、面の角が控えた頂点に無ければ、最初に見つけた理由で拒む。
    pub(crate) fn try_from頂点と面(頂点list: Vec<控えた頂点>, 面list: Vec<控えた面>) -> Result<Self, 頂点の移動の控えの生成Error> {
        let mut 頂点set: HashSet<&頂点の識別子> = HashSet::with_capacity(頂点list.len());
        for 頂点 in &頂点list {
            if !頂点.動かす前の位置().有限か() || !頂点.変位().有限か() {
                return Err(頂点の移動の控えの生成Error::値が有限でない { 頂点: 頂点.識別子().clone() });
            }
            if !頂点set.insert(頂点.識別子()) {
                return Err(頂点の移動の控えの生成Error::頂点の識別子が重なっている { 頂点: 頂点.識別子().clone() });
            }
        }
        let mut 面set = HashSet::with_capacity(面list.len());
        for 面 in &面list {
            if !面set.insert(面.識別子()) {
                return Err(頂点の移動の控えの生成Error::面の識別子が重なっている { 面: 面.識別子().clone() });
            }
            if let Some(角) = 面.角の頂点list().iter().find(|角| !頂点set.contains(*角)) {
                return Err(頂点の移動の控えの生成Error::面の角が控えた頂点に無い {
                    面: 面.識別子().clone(), 頂点: 角.clone()
                });
            }
        }
        Ok(Self { 頂点list, 面list })
    }

    /// @explain 控えた頂点の列。動かした頂点と、動かした頂点を角に持つ面の角の頂点である。
    pub fn 頂点list(&self) -> &[控えた頂点] {
        &self.頂点list
    }

    /// @explain 控えた面の列。動かした頂点を角に持つ面の全部である。
    pub fn 面list(&self) -> &[控えた面] {
        &self.面list
    }
}
