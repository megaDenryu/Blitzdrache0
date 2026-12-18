//! @proof @coupled @explain 道路のメッシュの中心線の標本: 道路のメッシュを張るための、中心線の上の1点と、そこでの進行方向と横方向の組。
//! 求め方はブラウザ版の `道路中心線標本列.ts` の `中心線標本列を作る` を写したものである。進行方向は、前後の標本を結ぶ弦を水平へ落としてならした向きである。

use blitz_design::{MValueObject, M不変Data};

use super::水平の向きdef::水平の向き;
use super::道路の中心線の標本def::道路の中心線の標本;
use crate::チャンクの北西の角から測った水平の位置;

/// @proof 道路のメッシュの中心線の標本とは、中心線の上の水平の位置と、そこでの単位長さの進行方向と、それを左へ直角に回した横方向の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 道路のメッシュの中心線の標本 {
    位置: チャンクの北西の角から測った水平の位置,
    進行方向: 水平の向き,
    横方向: 水平の向き,
}

impl M不変Data for 道路のメッシュの中心線の標本 {}
impl MValueObject for 道路のメッシュの中心線の標本 {}

impl 道路のメッシュの中心線の標本 {
    // @explain 曲線の標本list(2つ以上)から、向きまで決めたメッシュの中心線の標本listを作る。
    pub(crate) fn from標本list(標本list: &[道路の中心線の標本]) -> Vec<Self> {
        let 位置list: Vec<チャンクの北西の角から測った水平の位置> = 標本list.iter().map(道路の中心線の標本::水平の位置).collect();
        let mut 弦の向きlist = Vec::with_capacity(位置list.len().saturating_sub(1));
        let mut 直前の弦の向き = 水平の向き::東の向き();
        for 隣り合う位置 in 位置list.windows(2) {
            直前の弦の向き = 水平の向き::calc二点の間の向き(隣り合う位置[0], 隣り合う位置[1], 直前の弦の向き);
            弦の向きlist.push(直前の弦の向き);
        }
        位置list
            .iter()
            .enumerate()
            .map(|(行, 位置)| {
                let 手前の弦 = 行.checked_sub(1).and_then(|手前| 弦の向きlist.get(手前)).or_else(|| 弦の向きlist.get(行)).copied().unwrap_or(直前の弦の向き);
                let 次の弦 = 弦の向きlist.get(行).or_else(|| 行.checked_sub(1).and_then(|手前| 弦の向きlist.get(手前))).copied().unwrap_or(直前の弦の向き);
                let 進行方向 = 手前の弦.弦をならす(次の弦);
                Self {
                    位置: *位置,
                    進行方向,
                    横方向: 進行方向.左へ直角に回す(),
                }
            })
            .collect()
    }

    pub(crate) fn 位置(&self) -> チャンクの北西の角から測った水平の位置 {
        self.位置
    }

    pub(crate) fn 進行方向(&self) -> 水平の向き {
        self.進行方向
    }

    pub(crate) fn 横方向(&self) -> 水平の向き {
        self.横方向
    }

    // @explain 中心線から横方向へ横距離だけずらした位置。
    pub(crate) fn 横へずらした位置(&self, 横距離: f64) -> チャンクの北西の角から測った水平の位置 {
        self.横方向.位置から進める(self.位置, 横距離)
    }
}
