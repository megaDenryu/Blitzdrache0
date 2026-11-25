//! 頂点と面の組み立て: 2つの組み立て器が共有する、頂点と面を足し、全部が揃ってから不変条件を確かめる部分。
//! 面が指す頂点が実在するかと、識別子が重ならないかは、全部を足し終えるまで判定できない。足す操作は失敗せず、確かめる操作が、破られた不変条件を型付きの失敗で返す。面は頂点を識別子で指して足し、確かめた後は頂点の番号に変わる。

use std::collections::{HashMap, HashSet};

use blitz_design::MEntity;
use blitz_math::{ローカル, 位置};

use super::{メッシュの面, メッシュの頂点, 位相つきのメッシュの生成Error, 頂点の番号};
use crate::{面の識別子, 頂点の識別子};

/// 頂点と面の組み立てとは、足した頂点と、頂点を識別子で指した面を持つ、作業中の状態のことである。確かめると、頂点と面の並びになる。
#[derive(Default)]
pub(super) struct 頂点と面の組み立て {
    頂点list: Vec<メッシュの頂点>,
    組み立て中の面list: Vec<組み立て中の面>,
}

// 頂点を識別子で指した、確かめる前の面。
struct 組み立て中の面 {
    識別子: 面の識別子,
    角の頂点list: Vec<頂点の識別子>,
}

impl 頂点と面の組み立て {
    // 頂点を足す。足した順が、確かめた後の頂点の番号の順になる。
    pub(super) fn 頂点を足す(&mut self, 識別子: 頂点の識別子, 位置: 位置<ローカル>) {
        self.頂点list.push(メッシュの頂点::from識別子と位置(識別子, 位置));
    }

    // 面を足す。角は、頂点の識別子を表から見て反時計回りに並べる。
    pub(super) fn 面を足す(&mut self, 識別子: 面の識別子, 角の頂点list: Vec<頂点の識別子>) {
        self.組み立て中の面list.push(組み立て中の面 { 識別子, 角の頂点list });
    }

    // 不変条件を確かめて、頂点の並びと面の並びにする。
    pub(super) fn try_into頂点と面(self) -> Result<(Vec<メッシュの頂点>, Vec<メッシュの面>), 位相つきのメッシュの生成Error> {
        let 番号map = self.try_to頂点の番号map()?;
        let mut 現れた面set = HashSet::new();
        let mut 面list = Vec::with_capacity(self.組み立て中の面list.len());
        for 組み立て中 in self.組み立て中の面list {
            if !現れた面set.insert(組み立て中.識別子.clone()) {
                return Err(位相つきのメッシュの生成Error::面の識別子が重なった { 識別子: 組み立て中.識別子 });
            }
            let 角list = try_to角の番号list(&組み立て中.識別子, &組み立て中.角の頂点list, &番号map)?;
            面list.push(メッシュの面::from識別子と角(組み立て中.識別子, 角list));
        }
        Ok((self.頂点list, 面list))
    }

    // 頂点の識別子から頂点の番号を参照する Map を作る。同じ識別子の頂点が2つあれば拒む。
    fn try_to頂点の番号map(&self) -> Result<HashMap<頂点の識別子, 頂点の番号>, 位相つきのメッシュの生成Error> {
        let mut 番号map = HashMap::with_capacity(self.頂点list.len());
        for (添字, 頂点) in self.頂点list.iter().enumerate() {
            if 番号map.insert(頂点.識別子().clone(), 頂点の番号::from添字(添字)).is_some() {
                return Err(位相つきのメッシュの生成Error::頂点の識別子が重なった { 識別子: 頂点.識別子().clone() });
            }
        }
        Ok(番号map)
    }
}

// 角の数がこの数以下の面は、同じ頂点を2回使うかを、変換済みの角の列を順に見て確かめる。四角形などの普通の面では、面ごとに表を確保するより速いためである。これより多い面は表で確かめる。
const 列で重なりを確かめる角の数の上限: usize = 16;

// 面の角を頂点の番号へ変換する。角が3つに満たないか、頂点が実在しないか、同じ頂点を2回使うなら拒む。
fn try_to角の番号list(対象の面: &面の識別子, 角の頂点list: &[頂点の識別子], 番号map: &HashMap<頂点の識別子, 頂点の番号>) -> Result<Vec<頂点の番号>, 位相つきのメッシュの生成Error> {
    if 角の頂点list.len() < 3 {
        return Err(位相つきのメッシュの生成Error::面の角が3つに満たない {
            面: 対象の面.clone(),
            角の数: 角の頂点list.len(),
        });
    }
    let mut 使った頂点set = (角の頂点list.len() > 列で重なりを確かめる角の数の上限).then(HashSet::new);
    let mut 角list: Vec<頂点の番号> = Vec::with_capacity(角の頂点list.len());
    for 頂点 in 角の頂点list {
        let Some(番号) = 番号map.get(頂点) else {
            return Err(位相つきのメッシュの生成Error::面が実在しない頂点を指している {
                面: 対象の面.clone(), 頂点: 頂点.clone()
            });
        };
        let 使ったか = match &mut 使った頂点set {
            Some(使った頂点set) => !使った頂点set.insert(*番号),
            None => 角list.contains(番号),
        };
        if 使ったか {
            return Err(位相つきのメッシュの生成Error::面が同じ頂点を2回使っている {
                面: 対象の面.clone(), 頂点: 頂点.clone()
            });
        }
        角list.push(*番号);
    }
    Ok(角list)
}
