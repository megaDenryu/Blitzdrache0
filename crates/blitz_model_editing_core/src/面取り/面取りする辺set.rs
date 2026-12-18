//! @explain @see 面取りする辺Set: 選んだ辺のうち、面取りの条件を満たし、実際に面取りする辺の集まり。
//! 参照: `_doc/設計/モデル編集の道具の第2段/任務1bの設計.md` の「決めたこと」の2の最初の項。

use std::collections::BTreeSet;

use blitz_design::M不変Data;

use super::頂点の周りの角の置き換えdef::頂点の周りの角の置き換え;
use super::頂点の周りの面の輪def::頂点の周りの面の輪;
use crate::位相つきのメッシュの形::隣接表の読み取り::メッシュの隣接表;
use crate::{位相つきのメッシュ, 辺の番号};

// @explain @contract 面取りする辺Setとは、選んだ辺のうち、ちょうど2つの面が隣り合い、両端の頂点の周りの面が1つの輪に並び、両端の頂点のどちらにも、頂点を角に残す面の連続区間が2つ以上ない辺の集まりのことである。辺の番号ごとに面取りするかどうかの真偽値を持つ。
// 連続区間が2つ以上ある頂点は、頂点が輪の列に2回現れ、面取りの角の面が1つではふさげない(8本以上の辺が集まる頂点でだけ起きる)。条件を満たさない辺は面取りせず、計算は失敗しない(第1段の判断A1)。
#[derive(Debug, Clone)]
pub(super) struct 面取りする辺Set {
    面取りするかlist: Vec<bool>, // 辺の番号の順
}

impl M不変Data for 面取りする辺Set {}

impl 面取りする辺Set {
    // @explain @contract 選んだ辺から、面取りする辺を絞り込む。輪listは頂点の番号の順の、頂点の周りの面の輪であり、選んだ辺に触れない頂点と輪に並ばない頂点は None である。前提: 番号は入力のメッシュの辺の番号である。
    pub(super) fn from選んだ辺(入力: &位相つきのメッシュ, 隣接表: &メッシュの隣接表, 輪list: &[Option<頂点の周りの面の輪>], 対象の辺set: &BTreeSet<辺の番号>) -> Self {
        let mut 面取りするかlist = vec![false; 入力.辺list().len()];
        for 辺 in 対象の辺set {
            let 両端 = 入力.辺list().辺(*辺);
            let 両端が輪に並ぶか = 輪list[両端.小さい方の端().添字()].is_some() && 輪list[両端.大きい方の端().添字()].is_some();
            面取りするかlist[辺.添字()] = 隣接表.辺に隣り合う面list(*辺).len() == 2 && 両端が輪に並ぶか;
        }
        Self { 面取りするかlist }.with連続区間が2つ以上の頂点の辺を外した(輪list)
    }

    // @explain @contract 辺を面取りするか。前提: 辺は入力のメッシュの辺である。
    pub(super) fn 面取りするか(&self, 辺: 辺の番号) -> bool {
        self.面取りするかlist[辺.添字()]
    }

    // @explain @contract 頂点を角に残す面の連続区間が2つ以上ある頂点に触れる辺を、そういう頂点が無くなるまで外した集まり。辺を外すと、もう一方の端の頂点の周りの連続区間が変わるので、繰り返す。
    // 外す辺は、毎回、全部の頂点を見てから決めるので、結果は頂点を見る順によらない。辺は減るだけなので、繰り返しは終わる。
    #[must_use]
    fn with連続区間が2つ以上の頂点の辺を外した(self, 輪list: &[Option<頂点の周りの面の輪>]) -> Self {
        let mut 今 = self;
        loop {
            let 外す輪list: Vec<&頂点の周りの面の輪> = 輪list
                .iter()
                .flatten()
                .filter(|輪| 今.面取りする辺に触れるか(輪) && 頂点の周りの角の置き換え::from輪と面取りする辺(輪, &今).頂点を角に残す面の連続区間の数() >= 2)
                .collect();
            if 外す輪list.is_empty() {
                return 今;
            }
            let mut 面取りするかlist = 今.面取りするかlist.clone();
            外す輪list.iter().flat_map(|輪| 輪.角list()).for_each(|角| 面取りするかlist[角.出る辺().添字()] = false);
            今 = Self { 面取りするかlist };
        }
    }

    // @explain 輪の中心の頂点に触れる辺のどれかを面取りするか。
    pub(super) fn 面取りする辺に触れるか(&self, 輪: &頂点の周りの面の輪) -> bool {
        輪.角list().iter().any(|角| self.面取りするか(角.出る辺()))
    }
}
