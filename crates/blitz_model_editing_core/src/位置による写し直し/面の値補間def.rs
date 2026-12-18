//! @explain 控えた面を今の頂点位置へ移して作った三角形の索引と、控えた全頂点から決まる許容距離の2乗。

use blitz_math::{ローカル, 位置};

use super::三角形の索引def::三角形の索引;
use super::今の頂点の位置map::今の頂点の位置Map;
use super::値を持つ三角形list::値を持つ三角形List;
use super::距離の2乗def::距離の2乗;
use super::{控えた値の頂点, 範囲の外の扱い, 面の上で混ぜる値};
use crate::要素の識別子::識別子を鍵にするMap;
use crate::{メッシュの頂点List, 控えた面, 頂点の識別子};

#[derive(Debug, Clone, PartialEq)]
pub(super) struct 面の値補間<'a, 値> {
    索引: 三角形の索引<'a, 値>,
    許容距離の2乗: Option<距離の2乗>,
}

impl<'a, 値: 面の上で混ぜる値> 面の値補間<'a, 値> {
    pub(super) fn from頂点と面(頂点list: &[控えた値の頂点<'a, 値>], 面list: &[控えた面], 今の頂点list: &メッシュの頂点List, 範囲の外: &範囲の外の扱い<値::写し直した値>) -> Self {
        let 三角形list = calc全部の面を扇形に分けた三角形list(頂点list, 面list, 今の頂点list);
        let 許容距離の2乗 = 範囲の外.calc許容距離の2乗(頂点list.iter().map(|頂点| 頂点.位置()));
        Self {
            索引: 三角形の索引::from三角形list(三角形list),
            許容距離の2乗,
        }
    }

    pub(super) fn calc値(&self, 対象: 位置<ローカル>, 範囲の外: &範囲の外の扱い<値::写し直した値>) -> 値::写し直した値 {
        範囲の外.calc値(対象, &self.索引, self.許容距離の2乗)
    }
}

// @explain @contract @coupled 控えた面の全部を、面の順に、最初の角を共有する扇形の三角形へ分けて、三角形の列へ足す。面の角の位置は `今の頂点の位置Map` の規則で決め、角の値は控えた頂点の値である。
// 前提: 控えた面の角は、控えた頂点の列にある。
fn calc全部の面を扇形に分けた三角形list<'a, 値: 面の上で混ぜる値>(頂点list: &[控えた値の頂点<'a, 値>], 面list: &[控えた面], 今の頂点list: &メッシュの頂点List) -> 値を持つ三角形List<'a, 値> {
    let 頂点map: 識別子を鍵にするMap<&頂点の識別子, &控えた値の頂点<'a, 値>> = 頂点list.iter().map(|頂点| (頂点.識別子(), 頂点)).collect();
    let 今の位置map = 今の頂点の位置Map::from今の頂点list(今の頂点list);
    let mut 三角形list = 値を持つ三角形List::from見込み数(面list.len() * 2);
    let mut 角の位置list = Vec::new();
    for 面 in 面list {
        今の位置map.calc控えた面の角の位置list(面, |角| 控えた面の角の頂点(&頂点map, 角).位置(), &mut 角の位置list);
        三角形list.面を扇形に分けて三角形を足す(&角の位置list, 面.角の頂点list().iter().map(|角| 控えた面の角の頂点(&頂点map, 角).値()));
    }
    三角形list
}

// @explain 控えた頂点の表から、控えた面の角の頂点を返す。
fn 控えた面の角の頂点<'m, 'a, 値>(頂点map: &識別子を鍵にするMap<&頂点の識別子, &'m 控えた値の頂点<'a, 値>>, 角: &頂点の識別子) -> &'m 控えた値の頂点<'a, 値> {
    match 頂点map.get(角) {
        Some(頂点) => 頂点,
        None => panic!("控えた面の角は控えた頂点にある不変条件が破れている"),
    }
}
