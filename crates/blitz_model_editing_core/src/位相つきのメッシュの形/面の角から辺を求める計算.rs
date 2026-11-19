//! 面の角から辺を求める計算: 面の並びから、面の角の隣り合う2つの頂点を結ぶ辺の並びを求める。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 入力(面の並び)から答え(重ならない辺の並び)を返す1つの計算であり、メッシュの状態を読み書きしない。

use std::collections::HashSet;

use super::{メッシュの辺, メッシュの面};

/// 面の角の並びの隣り合う2つの頂点(最後の角と最初の角も隣り合う)を辺とし、同じ辺を最初の1回だけ残す。面を並びの順に、角を並びの順に見て、初めて現れた順に並べる。
pub(super) fn calc面の角から辺list(面list: &[メッシュの面]) -> Vec<メッシュの辺> {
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
