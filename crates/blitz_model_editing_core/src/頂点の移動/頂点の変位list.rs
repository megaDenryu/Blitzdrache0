//! @explain @contract 頂点の変位List: 画面が頂点の移動の操作に渡す、頂点の変位の列。重ならず有限であることを確認して作る。

use std::collections::HashSet;

use blitz_design::{MValueObject, M不変Data};

use super::{頂点の変位, 頂点の変位Listの生成Error};

/// @explain @contract 頂点の変位Listとは、動かす頂点を識別子で指した値と、その頂点を動かすローカルの変位の組の列のことである。画面が、ギズモの動きから頂点ごとの変位を計算して作り、コマンドで渡す。
/// 同じ頂点を2回動かさず、変位は有限である。作るときに確認する。頂点が箱の今の結果のメッシュに実在するかは、コマンドを確認するときに調べる。
#[derive(Debug, Clone, PartialEq)]
pub struct 頂点の変位List {
    変位list: Vec<頂点の変位>,
}

impl M不変Data for 頂点の変位List {}
impl MValueObject for 頂点の変位List {}

impl 頂点の変位List {
    /// @explain @contract 頂点の変位の列を確認して、頂点の変位Listを作る。同じ頂点が重なるか、変位が有限でなければ、最初に見つけた理由を返す。
    pub fn try_from頂点の変位list(変位list: Vec<頂点の変位>) -> Result<Self, 頂点の変位Listの生成Error> {
        let mut 現れた頂点set = HashSet::with_capacity(変位list.len());
        for 項目 in &変位list {
            let 頂点 = 項目.頂点();
            if !項目.変位().有限か() {
                return Err(頂点の変位Listの生成Error::変位が有限でない { 頂点: 頂点.clone() });
            }
            if !現れた頂点set.insert(頂点) {
                return Err(頂点の変位Listの生成Error::頂点が重なっている { 頂点: 頂点.clone() });
            }
        }
        Ok(Self { 変位list })
    }

    /// @contract 頂点の変位の列。渡した順である。
    pub fn 変位list(&self) -> &[頂点の変位] {
        &self.変位list
    }
}
