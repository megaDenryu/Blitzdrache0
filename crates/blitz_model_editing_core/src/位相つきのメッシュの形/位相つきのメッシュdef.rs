//! 位相つきのメッシュ本体。頂点と面と、面から決まる辺を持つ。作る関数はビルダーだけである。

use std::collections::HashSet;

use blitz_design::{MEntity, M共有される不変Data};

use super::{メッシュの辺, メッシュの面, メッシュの頂点, 頂点の番号};
use crate::頂点の識別子;

/// 位相つきのメッシュとは、識別子と位置を持つ頂点Listと、識別子と角Listを持つ面Listと、面の角から決まる辺Listを持つメッシュのことである。
/// 大きい値であり、層ごとの計算の結果が複製せずに `Arc` で共有して読むので、`M共有される不変Data` を名乗り、`Clone` を持たない。位置の型が `Eq` を持たないので、`PartialEq` だけを持つ。
#[derive(Debug, PartialEq)]
pub struct 位相つきのメッシュ {
    頂点list: Vec<メッシュの頂点>,
    面list: Vec<メッシュの面>,
    辺list: Vec<メッシュの辺>,
}

impl M共有される不変Data for 位相つきのメッシュ {}

impl 位相つきのメッシュ {
    /// 検めた頂点と面から、辺を求めてメッシュを作る。メッシュのビルダーだけが使う。辺は、面を並びの順に、角を並びの順に見て、初めて現れた順に並べる。
    pub(super) fn from確認済みの頂点と面(頂点list: Vec<メッシュの頂点>, 面list: Vec<メッシュの面>) -> Self {
        let 辺list = calc面の角から辺list(&面list);
        Self { 頂点list, 面list, 辺list }
    }

    /// 頂点の並び。並びの添字が、このメッシュの中の頂点の番号である。
    pub fn 頂点list(&self) -> &[メッシュの頂点] {
        &self.頂点list
    }

    /// 面の並び。
    pub fn 面list(&self) -> &[メッシュの面] {
        &self.面list
    }

    /// 辺の並び。面の角から決まり、同じ辺は初めて現れた1回だけを残して作るので、重ならない。
    pub fn 辺list(&self) -> &[メッシュの辺] {
        &self.辺list
    }

    /// 番号の頂点。前提: 番号がこのメッシュの頂点の並びの中にある(このメッシュの面の角から得た番号は満たす)。
    pub fn 頂点(&self, 番号: 頂点の番号) -> &メッシュの頂点 {
        &self.頂点list[番号.添字()]
    }

    /// 面の角を、頂点の識別子の並びへ変える。並びは面の角と同じ向きである。前提: 面がこのメッシュの面である。
    pub fn 面の角の頂点の識別子list(&self, 面: &メッシュの面) -> Vec<頂点の識別子> {
        面.角list().iter().map(|番号| self.頂点(*番号).識別子().clone()).collect()
    }
}

// 面の角の並びの隣り合う2つの頂点(最後の角と最初の角も隣り合う)を辺とし、同じ辺を最初の1回だけ残す。
fn calc面の角から辺list(面list: &[メッシュの面]) -> Vec<メッシュの辺> {
    let mut 現れた辺set = HashSet::new();
    let mut 辺list = Vec::new();
    for 面 in 面list {
        let 角list = 面.角list();
        for (添字, 角) in 角list.iter().enumerate() {
            let 次の角 = 角list[(添字 + 1) % 角list.len()];
            let 辺 = メッシュの辺::from隣り合う2つの頂点(*角, 次の角);
            if 現れた辺set.insert(辺) {
                辺list.push(辺);
            }
        }
    }
    辺list
}
