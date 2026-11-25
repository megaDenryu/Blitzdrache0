//! 控えた面を今の頂点位置へ移して作った三角形の索引と、控えた全頂点から決まる許容距離の2乗。

use std::collections::HashMap;

use blitz_design::MEntity;
use blitz_math::{ローカル, 位置};

use super::三角形の索引def::三角形の索引;
use super::値を持つ三角形listdef::値を持つ三角形List;
use super::距離の2乗def::距離の2乗;
use super::{控えた値の頂点, 範囲の外の扱い, 面の上で混ぜる値};
use crate::要素の識別子::識別子のハッシュ器;
use crate::{メッシュの頂点, 控えた面, 頂点の識別子};

#[derive(Debug, Clone, PartialEq)]
pub(super) struct 面の値補間<'a, 値> {
    索引: 三角形の索引<'a, 値>,
    許容距離の2乗: Option<距離の2乗>,
}

impl<'a, 値: 面の上で混ぜる値> 面の値補間<'a, 値> {
    pub(super) fn from頂点と面(頂点list: &[控えた値の頂点<'a, 値>], 面list: &[控えた面], 今の頂点list: &[メッシュの頂点], 範囲の外: &範囲の外の扱い<値::写し直した値>) -> Self {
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

// 控えた面の全部を、面の順に、最初の角を共有する扇形の三角形へ分けて、三角形の列へ足す。
fn calc全部の面を扇形に分けた三角形list<'a, 値: 面の上で混ぜる値>(頂点list: &[控えた値の頂点<'a, 値>], 面list: &[控えた面], 今の頂点list: &[メッシュの頂点]) -> 値を持つ三角形List<'a, 値> {
    let 頂点map: HashMap<&頂点の識別子, &控えた値の頂点<'a, 値>, 識別子のハッシュ器> = 頂点list.iter().map(|頂点| (頂点.識別子(), 頂点)).collect();
    let 今の位置map: HashMap<&頂点の識別子, 位置<ローカル>, 識別子のハッシュ器> = 今の頂点list.iter().map(|頂点| (頂点.識別子(), 頂点.位置())).collect();
    let mut 三角形list = 値を持つ三角形List::from見込み数(面list.len() * 2);
    for 面 in 面list {
        let 元の角list: Vec<&控えた値の頂点<'a, 値>> = 面.角の頂点list().iter().filter_map(|角| 頂点map.get(角).copied()).collect();
        let 角の位置list = calc面の角の位置list(面, &元の角list, &今の位置map);
        三角形list.面を扇形に分けた三角形を足す(&角の位置list, 元の角list.iter().map(|頂点| 頂点.値()));
    }
    三角形list
}

// 控えた面の角の位置。今のメッシュに角の頂点が全部あれば今の位置、1つでも無ければ控えた位置である。
fn calc面の角の位置list<'a, 値>(面: &控えた面, 元の角list: &[&控えた値の頂点<'a, 値>], 今の位置map: &HashMap<&頂点の識別子, 位置<ローカル>, 識別子のハッシュ器>) -> Vec<位置<ローカル>> {
    let 今の角の位置list: Option<Vec<位置<ローカル>>> = 面.角の頂点list().iter().map(|角| 今の位置map.get(角).copied()).collect();
    今の角の位置list.unwrap_or_else(|| 元の角list.iter().map(|頂点| 頂点.位置()).collect())
}
