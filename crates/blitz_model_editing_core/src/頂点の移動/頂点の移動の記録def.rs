//! 頂点の移動の記録: 手作業の箱の「頂点を動かす」が覚える、動かした頂点と、その周りの形。

use std::collections::HashSet;

use super::変位の有限の確認::変位が有限か;
use super::{記録した面, 記録した頂点, 頂点の移動の記録の生成Error};
use crate::頂点の識別子;
use blitz_design::{MValueObject, M不変Data};

/// 頂点の移動の記録とは、手作業の箱が覚える頂点の移動の、動かした頂点と、その頂点を角に持つ面の全部と、それらの面の角の頂点の、識別子と動かす前の位置と変位のことである。
/// 下の層を変えて識別子で追えなくなった頂点を位置から写し直すには、変える前の形のうち動きが0でない範囲を覆う面と、動かさなかった周りの頂点(変位が0の頂点)が要るので、動かした頂点だけでなく周りも持つ。
/// 生成する入口は2つある。コマンドの確認の中で箱の今の結果のメッシュから作る入口と、保存の形から読むときに値を確認して作る入口である。画面側からは作れない。画面側がメッシュを渡す形にすると、コアが渡されたメッシュの正しさを確かめられないため採らない。
#[derive(Debug, Clone, PartialEq)]
pub struct 頂点の移動の記録 {
    頂点list: Vec<記録した頂点>,
    面list: Vec<記録した面>,
}

impl M不変Data for 頂点の移動の記録 {}
impl MValueObject for 頂点の移動の記録 {}

impl 頂点の移動の記録 {
    /// 頂点と面を検めて、頂点の移動の記録を作る。保存の形から読むときと、メッシュから作るときが使う。
    /// 頂点の識別子と面の識別子が重なるか、位置か変位が有限でないか、面の角が記録の頂点に無ければ、最初に見つけた理由で拒む。
    pub(crate) fn try_from頂点と面(頂点list: Vec<記録した頂点>, 面list: Vec<記録した面>) -> Result<Self, 頂点の移動の記録の生成Error> {
        let mut 頂点set: HashSet<&頂点の識別子> = HashSet::with_capacity(頂点list.len());
        for 頂点 in &頂点list {
            if !頂点.動かす前の位置().有限か() || !変位が有限か(&頂点.変位()) {
                return Err(頂点の移動の記録の生成Error::値が有限でない { 頂点: 頂点.識別子().clone() });
            }
            if !頂点set.insert(頂点.識別子()) {
                return Err(頂点の移動の記録の生成Error::頂点が重なっている { 頂点: 頂点.識別子().clone() });
            }
        }
        let mut 面set = HashSet::with_capacity(面list.len());
        for 面 in &面list {
            if !面set.insert(面.識別子()) {
                return Err(頂点の移動の記録の生成Error::面が重なっている { 面: 面.識別子().clone() });
            }
            if let Some(角) = 面.角の頂点list().iter().find(|角| !頂点set.contains(*角)) {
                return Err(頂点の移動の記録の生成Error::面の角が記録の頂点に無い {
                    面: 面.識別子().clone(), 頂点: 角.clone()
                });
            }
        }
        Ok(Self { 頂点list, 面list })
    }

    /// 記録した頂点の列。動かした頂点と、動かした頂点を角に持つ面の角の頂点である。
    pub fn 頂点list(&self) -> &[記録した頂点] {
        &self.頂点list
    }

    /// 記録した面の列。動かした頂点を角に持つ面の全部である。
    pub fn 面list(&self) -> &[記録した面] {
        &self.面list
    }
}
