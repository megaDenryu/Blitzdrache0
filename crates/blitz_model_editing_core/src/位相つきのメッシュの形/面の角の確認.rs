//! @explain @purpose 面の角の確認: 組み立て器へ足した面1つの角を確認し、頂点の番号の列(面の角List)にする計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 組み立て中の状態は `頂点と面の組み立てdef.rs` が持ち、このファイルは、入力(面1つの識別子と角と、頂点の番号を探す表か足した頂点の列)から答え(面の角Listか、破られた不変条件)を返す計算だけを持つ。角の2つの指し方(識別子・番号)で同じ確認(角が3つ以上・同じ頂点を2回使わない)を共有する。

use std::collections::HashSet;

use blitz_design::MEntity;

use super::{メッシュの頂点, 位相つきのメッシュの生成Error, 面の角List, 頂点の番号};
use crate::要素の識別子::識別子を鍵にするMap;
use crate::{面の識別子, 頂点の識別子};

// @explain 頂点の識別子から頂点の番号を探す表。識別子は足した頂点の列から借りる。
pub(super) type 頂点の番号Map<'頂点> = 識別子を鍵にするMap<&'頂点 頂点の識別子, 頂点の番号>;

// @explain @contract 頂点の識別子で指した面の角を頂点の番号へ変換する。角が3つに満たないか、頂点が実在しないか、同じ頂点を2回使うなら拒む。
pub(super) fn try_to角list(対象の面: &面の識別子, 角の頂点list: &[頂点の識別子], 番号map: &頂点の番号Map<'_>) -> Result<面の角List, 位相つきのメッシュの生成Error> {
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

// @explain @contract 頂点の番号で指した面の角を確認し、そのまま返す。角が3つに満たないか、同じ頂点を2回使うなら拒む。番号は組み立て器が `頂点を足す` で返したものだけなので、足した頂点の範囲の外を指すならプログラムの誤りとして panic する。
pub(super) fn check番号で指した角list(対象の面: &面の識別子, 角list: 面の角List, 頂点list: &[メッシュの頂点]) -> Result<面の角List, 位相つきのメッシュの生成Error> {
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

// @contract 角が3つに満たない面を拒む。
fn check角が3つ以上ある(対象の面: &面の識別子, 角の数: usize) -> Result<(), 位相つきのメッシュの生成Error> {
    if 角の数 < 3 {
        return Err(位相つきのメッシュの生成Error::面の角が3つに満たない { 面: 対象の面.clone(), 角の数 });
    }
    Ok(())
}

// @explain @purpose 角の数がこの数以下の面は、同じ頂点を2回使っていないかを、前の角と順に比べて調べる。四角形などの普通の面では、面ごとに表を確保するより速いためである。これより多い面は表で調べる。
const 列で重なりを確認する角の数の上限: usize = 16;

// @explain 前の角と同じ頂点を指す角のうち、最初の角の添字。無ければ None を返す。
fn find2回使った角(角list: &[頂点の番号]) -> Option<usize> {
    if 角list.len() <= 列で重なりを確認する角の数の上限 {
        return (1..角list.len()).find(|添字| 角list[..*添字].contains(&角list[*添字]));
    }
    let mut 使った頂点set = HashSet::with_capacity(角list.len());
    角list.iter().position(|角| !使った頂点set.insert(*角))
}
