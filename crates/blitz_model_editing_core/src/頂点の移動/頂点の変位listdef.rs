//! 頂点の変位List: 画面が頂点の移動の操作に渡す、頂点と変位の組の列。重ならず有限であることを検めて作る。

use std::collections::HashSet;

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 変位};

use super::変位の有限の確認::変位が有限か;
use super::{頂点の変位, 頂点の変位Listの生成Error};
use crate::頂点の識別子;

/// 頂点の変位Listとは、動かす頂点を識別子で指した値と、その頂点を動かすローカルの変位の組の列のことである。画面が、ギズモの動きから頂点ごとの変位を計算して作り、コマンドで渡す。
/// 同じ頂点を2回動かさず、変位は有限である。作るときに確認する。頂点が箱の今の結果のメッシュに実在するかは、コマンドを確認するときに確かめる。
#[derive(Debug, Clone, PartialEq)]
pub struct 頂点の変位List {
    変位list: Vec<頂点の変位>,
}

impl M不変Data for 頂点の変位List {}
impl MValueObject for 頂点の変位List {}

impl 頂点の変位List {
    /// 頂点の識別子と変位の組の列を検めて、頂点の変位Listを作る。同じ頂点が重なるか、変位が有限でなければ、最初に見つけた理由で拒む。
    pub fn try_from組list(組list: Vec<(頂点の識別子, 変位<ローカル>)>) -> Result<Self, 頂点の変位Listの生成Error> {
        let mut 現れた頂点set = HashSet::new();
        let mut 変位list = Vec::with_capacity(組list.len());
        for (頂点, 変位) in 組list {
            if !変位が有限か(&変位) {
                return Err(頂点の変位Listの生成Error::変位が有限でない { 頂点 });
            }
            if !現れた頂点set.insert(頂点.clone()) {
                return Err(頂点の変位Listの生成Error::頂点が重なっている { 頂点 });
            }
            変位list.push(頂点の変位::from頂点と変位(頂点, 変位));
        }
        Ok(Self { 変位list })
    }

    /// 頂点と変位の組の列。渡した順である。
    pub fn 変位list(&self) -> &[頂点の変位] {
        &self.変位list
    }
}
