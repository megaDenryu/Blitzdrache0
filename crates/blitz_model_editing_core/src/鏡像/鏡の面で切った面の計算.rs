//! @explain 面の外周を入力の向きにたどり、残す区間の両端に辺の切り口を足す。
use super::切った後の頂点番号def::切った後の頂点番号;
use super::切り口に沿う輪の計算::calc切り口でつないだ輪list;
use super::鏡の面で切った頂点と切り口def::鏡の面で切った頂点と切り口;
use crate::{位相つきのメッシュ, 頂点の番号};

use super::残る外周def::{入力面の角の順, 残る外周};

impl 鏡の面で切った頂点と切り口 {
    pub(super) fn calc残る外周list(&self, 入力: &位相つきのメッシュ, 角list: &[頂点の番号]) -> Vec<残る外周> {
        let find残した頂点番号 = |角: usize| self.find残した頂点の番号(角list[角]);
        let Some(開始) = (0..角list.len()).find(|&角| find残した頂点番号(角).is_none()) else {
            return vec![残る外周 {
                最初の角: 入力面の角の順(0),
                頂点list: 角list.iter().filter_map(|番号| self.find残した頂点の番号(*番号)).collect(),
            }];
        };
        let mut 外周list = Vec::new();
        let mut 面上の外周list = Vec::new();
        let mut 頂点list = Vec::new();
        let mut 最初の角: Option<入力面の角の順> = None;
        for 歩数 in 1..=角list.len() {
            let 今 = (開始 + 歩数) % 角list.len();
            let 前 = (開始 + 歩数 - 1) % 角list.len();
            match (find残した頂点番号(前), find残した頂点番号(今)) {
                (None, None) => {}
                (前の点, Some(点)) => {
                    if 前の点.is_none() {
                        頂点list.extend(self.find隣り合う角の切り口(入力, 角list[前], 角list[今]));
                    }
                    頂点list.push(点);
                    let 順 = 入力面の角の順(今);
                    最初の角 = Some(最初の角.map_or(順, |前| 前.min(順)));
                }
                (Some(_), None) => {
                    頂点list.extend(self.find隣り合う角の切り口(入力, 角list[前], 角list[今]));
                    let 先頭 = 最初の角.take().unwrap_or_else(|| panic!("残る外周は入力の角を含む"));
                    if 頂点list.iter().any(|&点| !点.列の要素(&self.頂点list).面の上か) {
                        外周list.push(残る外周 {
                            最初の角: 先頭,
                            頂点list: std::mem::take(&mut 頂点list),
                        });
                    } else if 頂点list.len() >= 3 {
                        面上の外周list.push(残る外周 {
                            最初の角: 先頭,
                            頂点list: std::mem::take(&mut 頂点list),
                        });
                    }
                    頂点list.clear();
                }
            }
        }
        let mut 輪list = calc切り口でつないだ輪list(外周list, &self.頂点list);
        輪list.append(&mut 面上の外周list);
        輪list.sort_by_key(|輪| 輪.最初の角);
        輪list
    }
    fn find隣り合う角の切り口(&self, 入力: &位相つきのメッシュ, 一方: 頂点の番号, 他方: 頂点の番号) -> Option<切った後の頂点番号> {
        let 辺 = 入力.辺list().find辺の番号(一方, 他方).unwrap_or_else(|| panic!("面の隣り合う角には辺がある"));
        self.切り口(辺)
    }
}
