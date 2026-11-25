//! 頂点と面の組み立て: 2つの組み立て器が共有する、頂点と面を足し、全部が揃ってから不変条件を確かめる部分。
//! 面が指す頂点が実在するかと、識別子が重ならないかは、全部を足し終えるまで判定できない。足す操作は失敗せず、確かめる操作が、破られた不変条件を型付きの失敗で返す。面は頂点を識別子で指すか、足した頂点の番号で指して足し、確かめた後は頂点の番号の列(面の角List)になる。
//! 識別子の重なりを確かめる表は、識別子を複製せずに借り、識別子が持つハッシュの値をそのまま使う(`識別子のハッシュ器`)。

use std::collections::{HashMap, HashSet};

use blitz_design::MEntity;
use blitz_math::{ローカル, 位置};

use super::{メッシュの面, メッシュの頂点, 位相つきのメッシュの生成Error, 面の角List, 頂点の番号};
use crate::要素の識別子::識別子のハッシュ器;
use crate::{面の識別子, 頂点の識別子};

/// 頂点と面の組み立てとは、足した頂点と、頂点を識別子か番号で指した面を持つ、作業中の状態のことである。確かめると、頂点と面の並びになる。
#[derive(Default)]
pub(super) struct 頂点と面の組み立て {
    頂点list: Vec<メッシュの頂点>,
    組み立て中の面list: Vec<組み立て中の面>,
}

// 確かめる前の面。
struct 組み立て中の面 {
    識別子: 面の識別子,
    角: 組み立て中の角,
}

// 確かめる前の面の角の指し方。
enum 組み立て中の角 {
    頂点の識別子で指した(Vec<頂点の識別子>), // 頂点を識別子で指す。確かめるときに番号へ変える
    頂点の番号で指した(面の角List),          // 足した頂点の番号で指す。確かめるときに範囲と重なりだけを見る
}

// 頂点の識別子から頂点の番号を引く表。識別子は足した頂点の列から借りる。
type 頂点の番号map<'頂点> = HashMap<&'頂点 頂点の識別子, 頂点の番号, 識別子のハッシュ器>;

impl 頂点と面の組み立て {
    // 頂点を足し、完成したメッシュの中のその頂点の番号を返す。足した順が、確かめた後の頂点の番号の順になる。
    pub(super) fn 頂点を足す(&mut self, 識別子: 頂点の識別子, 位置: 位置<ローカル>) -> 頂点の番号 {
        let 番号 = 頂点の番号::from添字(self.頂点list.len());
        self.頂点list.push(メッシュの頂点::from識別子と位置(識別子, 位置));
        番号
    }

    // 面を足す。角は、頂点の識別子を表から見て反時計回りに並べる。
    pub(super) fn 面を足す(&mut self, 識別子: 面の識別子, 角の頂点list: Vec<頂点の識別子>) {
        self.組み立て中の面list.push(組み立て中の面 {
            識別子,
            角: 組み立て中の角::頂点の識別子で指した(角の頂点list),
        });
    }

    // 面を、足した頂点の番号(`頂点を足す` が返した番号)で指して足す。角は表から見て反時計回りに並べる。
    pub(super) fn 面を頂点の番号で足す(&mut self, 識別子: 面の識別子, 角list: 面の角List) {
        self.組み立て中の面list.push(組み立て中の面 {
            識別子,
            角: 組み立て中の角::頂点の番号で指した(角list),
        });
    }

    // 不変条件を確かめて、頂点の並びと面の並びにする。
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
        Ok((頂点list, 面list))
    }
}

// 頂点の識別子から頂点の番号を引く表を作る。同じ識別子の頂点が2つあれば拒む。
fn try_to頂点の番号map(頂点list: &[メッシュの頂点]) -> Result<頂点の番号map<'_>, 位相つきのメッシュの生成Error> {
    let mut 番号map = HashMap::with_capacity_and_hasher(頂点list.len(), 識別子のハッシュ器::default());
    for (添字, 頂点) in 頂点list.iter().enumerate() {
        if 番号map.insert(頂点.識別子(), 頂点の番号::from添字(添字)).is_some() {
            return Err(位相つきのメッシュの生成Error::頂点の識別子が重なった { 識別子: 頂点.識別子().clone() });
        }
    }
    Ok(番号map)
}

// 同じ識別子の面が2つあれば拒む。
fn check面の識別子が重ならない(面list: &[組み立て中の面]) -> Result<(), 位相つきのメッシュの生成Error> {
    let mut 現れた面set = HashSet::with_capacity_and_hasher(面list.len(), 識別子のハッシュ器::default());
    match 面list.iter().find(|組み立て中| !現れた面set.insert(&組み立て中.識別子)) {
        Some(重なった面) => Err(位相つきのメッシュの生成Error::面の識別子が重なった { 識別子: 重なった面.識別子.clone() }),
        None => Ok(()),
    }
}

// 頂点の識別子で指した面の角を頂点の番号へ変換する。角が3つに満たないか、頂点が実在しないか、同じ頂点を2回使うなら拒む。
fn try_to角list(対象の面: &面の識別子, 角の頂点list: &[頂点の識別子], 番号map: &頂点の番号map<'_>) -> Result<面の角List, 位相つきのメッシュの生成Error> {
    check角が3つ以上ある(対象の面, 角の頂点list.len())?;
    let 角list = 角の頂点list
        .iter()
        .map(|頂点| {
            番号map.get(頂点).copied().ok_or_else(|| 位相つきのメッシュの生成Error::面が実在しない頂点を指している {
                面: 対象の面.clone(), 頂点: 頂点.clone()
            })
        })
        .collect::<Result<面の角List, _>>()?;
    match find2回使った角(角list.角list()) {
        Some(添字) => Err(位相つきのメッシュの生成Error::面が同じ頂点を2回使っている {
            面: 対象の面.clone(),
            頂点: 角の頂点list[添字].clone(),
        }),
        None => Ok(角list),
    }
}

// 頂点の番号で指した面の角を確かめ、そのまま返す。角が3つに満たないか、同じ頂点を2回使うなら拒む。番号は組み立て器が `頂点を足す` で返したものだけなので、足した頂点の範囲の外を指すならプログラムの誤りとして panic する。
fn check番号で指した角list(対象の面: &面の識別子, 角list: 面の角List, 頂点list: &[メッシュの頂点]) -> Result<面の角List, 位相つきのメッシュの生成Error> {
    let 角の番号list = 角list.角list();
    check角が3つ以上ある(対象の面, 角の番号list.len())?;
    assert!(角の番号list.iter().all(|角| 角.添字() < 頂点list.len()), "面{対象の面:?}の角が、組み立て器へ足した頂点の範囲の外の番号を指している");
    match find2回使った角(角の番号list) {
        Some(添字) => Err(位相つきのメッシュの生成Error::面が同じ頂点を2回使っている {
            面: 対象の面.clone(),
            頂点: 頂点list[角の番号list[添字].添字()].識別子().clone(),
        }),
        None => Ok(角list),
    }
}

// 角が3つに満たない面を拒む。
fn check角が3つ以上ある(対象の面: &面の識別子, 角の数: usize) -> Result<(), 位相つきのメッシュの生成Error> {
    if 角の数 < 3 {
        return Err(位相つきのメッシュの生成Error::面の角が3つに満たない { 面: 対象の面.clone(), 角の数 });
    }
    Ok(())
}

// 角の数がこの数以下の面は、同じ頂点を2回使うかを、前の角と順に比べて確かめる。四角形などの普通の面では、面ごとに表を確保するより速いためである。これより多い面は表で確かめる。
const 列で重なりを確かめる角の数の上限: usize = 16;

// 前の角と同じ頂点を指す角のうち、最初の角の添字。無ければ None を返す。
fn find2回使った角(角list: &[頂点の番号]) -> Option<usize> {
    if 角list.len() <= 列で重なりを確かめる角の数の上限 {
        return (1..角list.len()).find(|添字| 角list[..*添字].contains(&角list[*添字]));
    }
    let mut 使った頂点set = HashSet::with_capacity(角list.len());
    角list.iter().position(|角| !使った頂点set.insert(*角))
}
