//! @explain @contract 頂点と面の組み立て: 2つの組み立て器が共有する、頂点と面を足し、全部が揃ってから不変条件を確認する部分。
//! 面が指す頂点が実在するかと、識別子が重ならないかは、全部を足し終えるまで判定できない。足す操作は失敗せず、確認する操作が、破られた不変条件を型付きのエラーで返す。面は頂点を識別子で指すか、足した頂点の番号で指して足し、確認した後は頂点の番号の列(面の角List)になる。
//! 識別子の重なりを調べる表は、識別子を複製せずに借り、識別子が持つハッシュの値をそのまま使う(`識別子のハッシュ器`)。面1つの角の確認は `面の角の確認.rs` が持つ。

use std::collections::{HashMap, HashSet};

use blitz_design::MEntity;
use blitz_math::{ローカル, 位置};

use super::面の角の確認::{check番号で指した角list, try_to角list, 頂点の番号Map};
use super::{メッシュの面, メッシュの頂点, 位相つきのメッシュの生成Error, 面の角List, 頂点の番号};
use crate::要素の識別子::{識別子のSet, 識別子のハッシュ器};
use crate::{面の識別子, 頂点の識別子};

/// @explain 頂点と面の組み立てとは、足した頂点と、頂点を識別子か番号で指した面を持つ、作業中の状態のことである。確認すると、頂点の列と面の列になる。
#[derive(Default)]
pub(super) struct 頂点と面の組み立て {
    頂点list: Vec<メッシュの頂点>,
    組み立て中の面list: Vec<組み立て中の面>,
}

// @explain 確認する前の面。
struct 組み立て中の面 {
    識別子: 面の識別子,
    角: 組み立て中の角,
}

// @explain 確認する前の面の角の指し方。
enum 組み立て中の角 {
    頂点の識別子で指した(Vec<頂点の識別子>), // 頂点を識別子で指す。確認するときに番号へ変える
    頂点の番号で指した(面の角List),          // 足した頂点の番号で指す。確認するときに範囲と重なりだけを見る
}

impl 頂点と面の組み立て {
    // @explain @contract 頂点を足し、完成したメッシュの中のその頂点の番号を返す。足した順が、確認した後の頂点の番号の順になる。
    pub(super) fn 頂点を足す(&mut self, 識別子: 頂点の識別子, 位置: 位置<ローカル>) -> 頂点の番号 {
        let 番号 = 頂点の番号::from添字(self.頂点list.len());
        self.頂点list.push(メッシュの頂点::from識別子と位置(識別子, 位置));
        番号
    }

    // @explain 面を足す。角は、頂点の識別子を表から見て反時計回りに並べる。
    pub(super) fn 面を足す(&mut self, 識別子: 面の識別子, 角の頂点list: Vec<頂点の識別子>) {
        self.組み立て中の面list.push(組み立て中の面 {
            識別子,
            角: 組み立て中の角::頂点の識別子で指した(角の頂点list),
        });
    }

    // @explain 面を、足した頂点の番号(`頂点を足す` が返した番号)で指して足す。角は表から見て反時計回りに並べる。
    pub(super) fn 面を頂点の番号で足す(&mut self, 識別子: 面の識別子, 角list: 面の角List) {
        self.組み立て中の面list.push(組み立て中の面 {
            識別子,
            角: 組み立て中の角::頂点の番号で指した(角list),
        });
    }

    // @explain @contract 不変条件を確認して、頂点の列と面の列にする。
    pub(super) fn try_into頂点と面(self) -> Result<(Vec<メッシュの頂点>, Vec<メッシュの面>), 位相つきのメッシュの生成Error> {
        let Self { 頂点list, 組み立て中の面list } = self;
        let 番号map = try_to頂点の番号map(&頂点list)?;
        check面の識別子が重ならない(&組み立て中の面list)?;
        let 面list = 組み立て中の面list
            .into_iter()
            .map(|組み立て中| {
                let 角list = match 組み立て中.角 {
                    組み立て中の角::頂点の識別子で指した(角の頂点list) => try_to角list(&組み立て中.識別子, &角の頂点list, &番号map)?,
                    組み立て中の角::頂点の番号で指した(角list) => check番号で指した角list(&組み立て中.識別子, 角list, &頂点list)?,
                };
                Ok(メッシュの面::from識別子と角(組み立て中.識別子, 角list))
            })
            .collect::<Result<Vec<_>, _>>()?;
        drop(番号map);
        Ok((頂点list, 面list))
    }
}

// @explain @contract 頂点の識別子から頂点の番号を探す表を作る。同じ識別子の頂点が2つあれば拒む。
fn try_to頂点の番号map(頂点list: &[メッシュの頂点]) -> Result<頂点の番号Map<'_>, 位相つきのメッシュの生成Error> {
    let mut 番号map: 頂点の番号Map<'_> = HashMap::with_capacity_and_hasher(頂点list.len(), 識別子のハッシュ器::default());
    for (添字, 頂点) in 頂点list.iter().enumerate() {
        if 番号map.insert(頂点.識別子(), 頂点の番号::from添字(添字)).is_some() {
            return Err(位相つきのメッシュの生成Error::頂点の識別子が重なった { 識別子: 頂点.識別子().clone() });
        }
    }
    Ok(番号map)
}

// @contract 同じ識別子の面が2つあれば拒む。
fn check面の識別子が重ならない(面list: &[組み立て中の面]) -> Result<(), 位相つきのメッシュの生成Error> {
    let mut 現れた面set: 識別子のSet<&面の識別子> = HashSet::with_capacity_and_hasher(面list.len(), 識別子のハッシュ器::default());
    match 面list.iter().find(|組み立て中| !現れた面set.insert(&組み立て中.識別子)) {
        Some(重なった面) => Err(位相つきのメッシュの生成Error::面の識別子が重なった { 識別子: 重なった面.識別子.clone() }),
        None => Ok(()),
    }
}
