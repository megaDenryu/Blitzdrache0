//! @explain 控えた面: 頂点の移動の控えや控えた形が持つ、面1つの識別子と、角の頂点の列。

use std::collections::HashSet;

use blitz_design::{MEntity, MValueObject, M不変Data};

use crate::{メッシュの面, 位相つきのメッシュ, 控えた面の生成Error, 面の識別子, 頂点の識別子};

/// @explain @contract 控えた面とは、頂点の移動の控えや控えた形が持つ面1つについて、面の識別子と、角の頂点の識別子の列の組のことである。
/// 角は、表から見て反時計回りの順である。角の頂点は、控えた頂点に全部含まれる。
/// 保存の形から読むときは、1つの面が同じ頂点を角に2回使っていないことを、作るときに確認する。メッシュから作るときは、メッシュの面が同じ頂点を2回使わないことが保証されているため、確認しない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 控えた面 {
    識別子: 面の識別子,
    角の頂点list: Vec<頂点の識別子>,
}

impl M不変Data for 控えた面 {}
impl MValueObject for 控えた面 {}

impl 控えた面 {
    /// @explain @contract メッシュと、そのメッシュの面から、控えた面を作る。角の頂点は、面の角の順にメッシュの頂点の識別子を並べる。前提: 面がこのメッシュに属する面である。
    pub(crate) fn fromメッシュと面(メッシュ: &位相つきのメッシュ, 面: &メッシュの面) -> Self {
        Self {
            識別子: 面.識別子().clone(),
            角の頂点list: メッシュ.面の角の頂点の識別子list(面),
        }
    }

    /// @contract 面の識別子と、角の頂点の識別子の列に重複がないかを確認して、控えた面を作る。同じ頂点を角に2回使っていれば断る。
    pub(crate) fn try_from識別子と角の頂点(識別子: 面の識別子, 角の頂点list: Vec<頂点の識別子>) -> Result<Self, 控えた面の生成Error> {
        let mut 角set = HashSet::with_capacity(角の頂点list.len());
        for 角 in &角の頂点list {
            if !角set.insert(角) {
                return Err(控えた面の生成Error::面が同じ頂点を2回使っている { 面: 識別子, 頂点: 角.clone() });
            }
        }
        Ok(Self { 識別子, 角の頂点list })
    }

    pub fn 識別子(&self) -> &面の識別子 {
        &self.識別子
    }

    pub fn 角の頂点list(&self) -> &[頂点の識別子] {
        &self.角の頂点list
    }
}
