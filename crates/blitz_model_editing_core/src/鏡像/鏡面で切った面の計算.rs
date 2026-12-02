//! 面の外周を入力の向きにたどり、残す区間の両端に辺の切り口を足す。
use super::切り口に沿う輪の計算::切り口でつないだ輪;
use super::鏡面で切った頂点def::鏡面で切った頂点列;
use crate::{位相つきのメッシュ, 頂点の番号};

use super::残る外周def::残る外周;

impl 鏡面で切った頂点列 {
    pub(super) fn calc残る面(&self, 入力: &位相つきのメッシュ, 角list: &[頂点の番号]) -> Vec<残る外周> {
        let 残る = |角: usize| self.残った頂点[角list[角].添字()];
        let Some(開始) = (0..角list.len()).find(|&角| 残る(角).is_none()) else {
            return vec![残る外周 { 最初の角: 0, 頂点list: 角list.iter().filter_map(|番号| self.残った頂点[番号.添字()]).collect() }];
        };
        let 切り口 = |一方, 他方| {
            let 辺 = 入力.find辺の番号(一方, 他方).unwrap_or_else(|| panic!("面の隣り合う角には辺がある"));
            self.辺の切り口[辺.添字()]
        };
        let mut 外周list = Vec::new();
        let mut 面上の部分 = Vec::new();
        let mut 頂点list = Vec::new();
        let mut 最初の角 = usize::MAX;
        for 歩数 in 1..=角list.len() {
            let 今 = (開始 + 歩数) % 角list.len();
            let 前 = (開始 + 歩数 - 1) % 角list.len();
            match (残る(前), 残る(今)) {
                (None, None) => {}
                (前の点, Some(点)) => {
                    if 前の点.is_none() { 頂点list.extend(切り口(角list[前], 角list[今])); }
                    頂点list.push(点);
                    最初の角 = 最初の角.min(今);
                }
                (Some(_), None) => {
                    頂点list.extend(切り口(角list[前], 角list[今]));
                    if 頂点list.iter().any(|&点| !self.頂点list[点].面の上) {
                        外周list.push(残る外周 { 最初の角, 頂点list: std::mem::take(&mut 頂点list) });
                    } else if 頂点list.len() >= 3 {
                        面上の部分.push(残る外周 { 最初の角, 頂点list: std::mem::take(&mut 頂点list) });
                    }
                    頂点list.clear();
                    最初の角 = usize::MAX;
                }
            }
        }
        let mut 輪list = 切り口でつないだ輪(外周list, &self.頂点list);
        輪list.append(&mut 面上の部分);
        輪list.sort_by_key(|輪| 輪.最初の角);
        輪list
    }
}
