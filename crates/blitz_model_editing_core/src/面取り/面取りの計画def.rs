//! @explain @see 面取りの計画: 入力のメッシュと選んだ辺と分割数から、面取りする辺と、頂点の周りの角の置き換えと、面取りの弧と角の網を決め、面取りの後の面を計算する。位置は持たず、位相と識別子だけを決める。
//! 参照: `_doc/設計/モデル編集の道具の第2段/任務1bの設計.md` の「決めたこと」の2。`_doc/設計/モデル編集のパネルの層の並べ替えと見せ方/任務A2の設計.md` の 2.2 と 10節の反論3。

use std::collections::{BTreeSet, HashMap};

use blitz_math::メートル;

use super::面取りする辺set::面取りする辺Set;
use super::面取りする辺の両端の弧def::面取りする辺の両端の弧;
use super::面取りの丸みの形def::面取りの丸みの形;
use super::面取りの分割数;
use super::面取りの弧map::面取りの弧Map;
use super::面取りの後の角def::面取りの後の角;
use super::面取りの後の面def::面取りの後の面;
use super::面取りの角の網def::面取りの角の網;
use super::頂点の周りの角の置き換えdef::頂点の周りの角の置き換え;
use super::頂点の周りの面の輪def::頂点の周りの面の輪;
use crate::位相つきのメッシュの形::隣接表の読み取り::メッシュの隣接表;
use crate::{位相つきのメッシュ, 要素の生成操作, 辺の番号, 面の番号, 頂点の番号};

// @explain @purpose 面取りの計画とは、入力のメッシュに対して、面取りする辺の集まりと、面取りする辺に触れる頂点ごとの角の置き換えと、面取りする辺の両端の弧と、三角形の格子でふさぐ角の網を決めたもののことである。入力を借りて1回の計算の中だけで使う作業の値であるため、不変の値のマーカーを付けない。
#[derive(Debug, Clone)]
pub(super) struct 面取りの計画<'入力> {
    入力: &'入力 位相つきのメッシュ,
    隣接表: メッシュの隣接表,
    辺set: 面取りする辺Set,
    置き換えlist: Vec<Option<頂点の周りの角の置き換え>>, // 頂点の番号の順。面取りする辺に触れない頂点は無し
    弧map: 面取りの弧Map,
    網map: HashMap<頂点の番号, 面取りの角の網>, // 三角形の格子でふさぐ角の頂点だけが持つ
}

impl<'入力> 面取りの計画<'入力> {
    // @explain @contract 入力のメッシュと選んだ辺と分割数から、計画を作る。前提: 番号は入力のメッシュの辺の番号である。
    pub(super) fn from選んだ辺(入力: &'入力 位相つきのメッシュ, 対象の辺set: &BTreeSet<辺の番号>, 分割数: 面取りの分割数) -> Self {
        let 隣接表 = メッシュの隣接表::from位相つきのメッシュ(入力);
        let 輪list = calc選んだ辺に触れる頂点の輪list(入力, &隣接表, 対象の辺set);
        let 辺set = 面取りする辺Set::from選んだ辺(入力, &隣接表, &輪list, 対象の辺set);
        let 置き換えlist: Vec<Option<頂点の周りの角の置き換え>> = 輪list
            .iter()
            .map(|輪| 輪.as_ref().filter(|輪| 辺set.面取りする辺に触れるか(輪)).map(|輪| 頂点の周りの角の置き換え::from輪と面取りする辺(輪, &辺set)))
            .collect();
        let 弧map = 面取りの弧Map::from置き換えlist(入力, &置き換えlist, &辺set, 分割数);
        let 網map = 置き換えlist
            .iter()
            .flatten()
            .filter_map(|置き換え| 面取りの角の網::from頂点の角の置き換え(入力, 置き換え, &弧map, 分割数))
            .map(|網| (網.頂点(), 網))
            .collect();
        Self {
            入力,
            隣接表,
            辺set,
            置き換えlist,
            弧map,
            網map,
        }
    }

    // @explain @contract 入力の頂点が、面取りの後も残るか。面取りする辺に触れる頂点は、頂点を角に残す面が1つでもあれば残る。
    pub(super) fn 頂点が残るか(&self, 頂点: 頂点の番号) -> bool {
        self.置き換えlist[頂点.添字()].as_ref().is_none_or(|置き換え| 置き換え.頂点を残すか())
    }

    // @explain 面取りの後の面の全部。入力の面を入力の順に、続けて面取りの面を辺の順(1本の辺の中は弧の目盛りの順)に、面取りの角の面か角の網の面を頂点の順に並べる。
    pub(super) fn calc面取りの後の面list(&self, 生成操作: 要素の生成操作) -> Vec<面取りの後の面> {
        let 元の面list = self.入力.面list().iter面の番号と面().map(|(面, _)| 面取りの後の面::from元の面(self.入力, 面, self.find置き換えた元の面の角list(面)));
        let 面取りの面list = self
            .入力
            .辺list()
            .iter辺の番号と辺()
            .filter(|(辺, _)| self.辺set.面取りするか(*辺))
            .flat_map(|(辺, _)| self.calc両端の弧(辺).calc面取りの面list(self.入力, 生成操作));
        let 角の面list = self.置き換えlist.iter().flatten().flat_map(|置き換え| {
            let 周りの面list = 置き換え.calc周りの面list();
            match self.網map.get(&置き換え.頂点()) {
                Some(網) => 網.calc面list(self.入力, 生成操作, &周りの面list),
                None => 面取りの後の面::calc面取りの角の面(self.入力, 置き換え.頂点(), 生成操作, 置き換え.calc角の面の角list(&self.弧map), 周りの面list).into_iter().collect(),
            }
        });
        元の面list.chain(面取りの面list).chain(角の面list).collect()
    }

    // @explain 幅を決めた後の、弧の点と網の点の位置を決める丸みの形。
    pub(super) fn calc丸みの形(&self, 幅: メートル) -> 面取りの丸みの形 {
        面取りの丸みの形::from弧と網(self.入力, 幅, &self.弧map, self.網map.values())
    }

    // @explain @contract 入力の面の角を、角ごとに置き換えた面取りの後の角。面取りする辺に触れない頂点の角は、元の頂点のままである。面取りする辺の端をふさぐ面は、弧の点を挟む。角の頂点がどれも面取りする辺に触れない面は、置き換える角が無いので無し。
    fn find置き換えた元の面の角list(&self, 面: 面の番号) -> Option<Vec<面取りの後の角>> {
        if self.入力.面list().面(面).角list().iter().all(|頂点| self.置き換えlist[頂点.添字()].is_none()) {
            return None;
        }
        let mut 角list = Vec::with_capacity(self.入力.面list().面(面).角list().len());
        for 頂点 in self.入力.面list().面(面).角list() {
            match &self.置き換えlist[頂点.添字()] {
                Some(置き換え) => 角list.extend(置き換え.iter弧の点を挟んだ角(面, &self.弧map)),
                None => 角list.push(面取りの後の角::元の頂点(*頂点)),
            }
        }
        Some(角list)
    }

    // @explain 面取りする辺の、両側の面と両端の弧。辺を始点から終点へ通る面を一方、逆に通る面を他方とする。
    fn calc両端の弧(&self, 辺: 辺の番号) -> 面取りする辺の両端の弧 {
        let [一方, 他方] = self.隣接表.辺に隣り合う面list(辺) else {
            panic!("面取りする辺はちょうど2つの面に隣り合う不変条件が破れている: 辺{辺:?}");
        };
        面取りする辺の両端の弧::from両側の面と両端の弧(辺, [一方.面(), 他方.面()], *self.弧map.弧(一方.始点(), 辺), *self.弧map.弧(一方.終点(), 辺))
    }
}

// @explain @purpose 頂点の番号の順に、選んだ辺に触れる頂点なら頂点の周りの面の輪(輪に並ばなければ None)を、触れない頂点なら None を並べる。輪を計算する対象を、面取りしうる辺の端だけに絞る。
fn calc選んだ辺に触れる頂点の輪list(入力: &位相つきのメッシュ, 隣接表: &メッシュの隣接表, 対象の辺set: &BTreeSet<辺の番号>) -> Vec<Option<頂点の周りの面の輪>> {
    let mut 触れるかlist = vec![false; 入力.頂点list().len()];
    for 辺 in 対象の辺set {
        触れるかlist[入力.辺list().辺(*辺).小さい方の端().添字()] = true;
        触れるかlist[入力.辺list().辺(*辺).大きい方の端().添字()] = true;
    }
    入力
        .頂点list()
        .iter頂点の番号と頂点()
        .map(|(頂点, _)| if 触れるかlist[頂点.添字()] { 頂点の周りの面の輪::find(入力, 隣接表, 頂点) } else { None })
        .collect()
}
