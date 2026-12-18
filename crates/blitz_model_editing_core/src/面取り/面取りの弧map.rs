//! @explain @see 面取りの弧Map: 面取りする辺の端の頂点と辺の組から、その端の面取りの弧を調べる表。
//! 参照: `_doc/設計/モデル編集のパネルの層の並べ替えと見せ方/任務A2の設計.md` の 2.2。

use std::collections::HashMap;

use blitz_design::{MEntity, M不変Data};

use super::面取りする辺set::面取りする辺Set;
use super::面取りの分割数;
use super::面取りの弧def::面取りの弧;
use super::頂点の周りの角の置き換えdef::頂点の周りの角の置き換え;
use crate::{位相つきのメッシュ, 辺の番号, 頂点の番号};

// @explain @contract 面取りの弧Mapとは、面取りする辺 e と、その両端の頂点 v のそれぞれについて、(v, e) の組からその端の面取りの弧を調べられるようにしたもののことである。面取りの面と、面取りの角の面と、面取りする辺の端をふさぐ面と、角の網が、同じ端で同じ弧を使い、弧の点を共有する。
// 表の大きさは面取りする辺の数の2倍であり、メッシュの大きさに依らない。
#[derive(Debug, Clone)]
pub(super) struct 面取りの弧Map {
    弧map: HashMap<(頂点の番号, 辺の番号), 面取りの弧>,
}

impl M不変Data for 面取りの弧Map {}

impl 面取りの弧Map {
    // @explain @contract 頂点ごとの角の置き換えから作る。弧の零の側を決める頂点の識別子の比べ合わせは、辺ごとに1回だけ行う。頂点の周りの面の輪で、面の出る辺が面取りする辺なら、その面と輪の次の面の置き換えから、その辺の弧を作る。置き換えlistは頂点の番号の順で、面取りする辺に触れない頂点は無しである。
    pub(super) fn from置き換えlist(入力: &位相つきのメッシュ, 置き換えlist: &[Option<頂点の周りの角の置き換え>], 辺set: &面取りする辺Set, 分割数: 面取りの分割数) -> Self {
        let mut 弧map = HashMap::new();
        let mut 番号の小さい方が小さい方の端かmap: HashMap<辺の番号, bool> = HashMap::new();
        for 置き換え in 置き換えlist.iter().flatten() {
            let 面の置き換えlist = 置き換え.面の置き換えlist();
            for (位置, 前の面) in 面の置き換えlist.iter().enumerate().filter(|(_, 面)| 辺set.面取りするか(面.出る辺())) {
                let 次の面 = &面の置き換えlist[(位置 + 1) % 面の置き換えlist.len()];
                let 両端 = 入力.辺list().辺(前の面.出る辺());
                let 番号の小さい方が小さい方の端か = *番号の小さい方が小さい方の端かmap
                    .entry(前の面.出る辺())
                    .or_insert_with(|| 入力.頂点list().頂点(両端.小さい方の端()).識別子() < 入力.頂点list().頂点(両端.大きい方の端()).識別子());
                let 頂点が小さい方の端か = 番号の小さい方が小さい方の端か == (両端.小さい方の端() == 置き換え.頂点());
                let 弧 = 面取りの弧::from輪で隣り合う面の置き換え(置き換え.頂点(), 前の面, 次の面, 頂点が小さい方の端か, 分割数);
                弧map.insert((置き換え.頂点(), 弧.辺()), 弧);
            }
        }
        Self { 弧map }
    }

    // @explain 頂点 v と辺 e の弧。e が面取りする辺でなければ無し。
    pub(super) fn find弧(&self, 頂点: 頂点の番号, 辺: 辺の番号) -> Option<&面取りの弧> {
        self.弧map.get(&(頂点, 辺))
    }

    // @explain @contract 頂点 v と面取りする辺 e の弧。前提: e は面取りする辺で、v はその端である。
    pub(super) fn 弧(&self, 頂点: 頂点の番号, 辺: 辺の番号) -> &面取りの弧 {
        match self.find弧(頂点, 辺) {
            Some(弧) => 弧,
            None => panic!("面取りする辺の両端は面取りの弧を持つ不変条件が破れている: 頂点{頂点:?}・辺{辺:?}"),
        }
    }

    // @explain @contract 全部の弧を取り出す。順は決まっていない。
    pub(super) fn iter弧(&self) -> impl Iterator<Item = &面取りの弧> {
        self.弧map.values()
    }
}
