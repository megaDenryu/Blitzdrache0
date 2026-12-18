//! @explain 投影した島: 同じ方向で辺を共有する面の集まりの、面の角と、面の角を投影の平面へ写した点。

use blitz_design::{MValueObject, M不変Data};

use super::{島の並べ方, 島を置くマス, 投影した点, 投影の方向};
use crate::{UVの位置, 面の角の番号};

// @explain @contract 投影した島とは、箱の6方向への投影で、同じ投影の方向を選び辺を共有する面を1つにまとめた島の、面の角ごとの番号と投影した点の列と、その点の境界箱のことである。面の角は1つ以上ある。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 投影した島 {
    方向: 投影の方向,
    面の角list: Vec<(面の角の番号, 投影した点)>,
    左下: 投影した点,
    右上: 投影した点,
}

impl M不変Data for 投影した島 {}
impl MValueObject for 投影した島 {}

impl 投影した島 {
    // @contract 前提: 面の角の列が空でない(島は面を1つ以上持ち、面は角を3つ以上持つ)。
    pub(super) fn from方向と面の角list(方向: 投影の方向, 面の角list: Vec<(面の角の番号, 投影した点)>) -> Self {
        let Some(&(_, 最初の点)) = 面の角list.first() else {
            panic!("投影した島は面の角を1つ以上持つという不変条件が破れている");
        };
        let (左下, 右上) = 面の角list.iter().fold((最初の点, 最初の点), |(左下, 右上), (_, 点)| (左下.with成分ごとの最小(*点), 右上.with成分ごとの最大(*点)));
        Self { 方向, 面の角list, 左下, 右上 }
    }

    pub(super) fn 方向(&self) -> 投影の方向 {
        self.方向
    }

    // @explain 島の大きさ。境界箱の、3次元の長さで測った幅と高さの大きい方である。
    pub(super) fn calc大きさ(&self) -> f64 {
        (self.右上.u() - self.左下.u()).max(self.右上.v() - self.左下.v())
    }

    // @explain 島の面の角について、並べ方とマスに従って置いた UV の位置を、面の角の番号とともに取り出す。
    pub(super) fn iter置いたuvの位置<'a>(&'a self, 並べ方: &'a 島の並べ方, マス: 島を置くマス) -> impl Iterator<Item = (面の角の番号, UVの位置)> + 'a {
        self.面の角list.iter().map(move |(番号, 点)| (*番号, 並べ方.calc置いたuvの位置(マス, self.左下, *点)))
    }
}
