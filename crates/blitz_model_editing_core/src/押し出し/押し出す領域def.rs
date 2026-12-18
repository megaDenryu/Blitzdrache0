//! @explain 押し出す領域: 入力のメッシュの選んだ面の全部を1つにした領域。どの面を選んだかと、入力のメッシュの隣接表を持ち、縁の辺とその隣の面を答える。

use std::collections::BTreeSet;

use blitz_design::M不変Data;

use crate::位相つきのメッシュの形::隣接表の読み取り::{メッシュの隣接表, 辺に隣り合う面, 頂点を角に持つ面};
use crate::{位相つきのメッシュ, 辺の番号, 面の番号, 頂点の番号};

// @explain @purpose 押し出す領域とは、入力のメッシュの選んだ面の全部を1つにまとめた領域のことである。面の番号ごとに選んだ面かを持ち、入力のメッシュの隣接表を持つ。
// 縁の辺とは、選んだ面がちょうど1つ隣り合う辺のことであり、押し出しは縁の辺ごとに側面を作る。選んだ面が2つ以上隣り合う辺は、縁の辺としない(3つ以上の面が隣り合う辺で、側面の識別子が重ならないため)。
#[derive(Debug, Clone)]
pub(super) struct 押し出す領域 {
    隣接表: メッシュの隣接表,
    選んだ面かlist: Vec<bool>, // 面の番号の順。選んだ面なら真
}

impl M不変Data for 押し出す領域 {}

impl 押し出す領域 {
    // @explain @contract 入力のメッシュと、選んだ面の番号の集合から、押し出す領域を作る。前提: 番号は入力のメッシュの面の番号である。
    pub(super) fn from選んだ面(入力: &位相つきのメッシュ, 面の選択: &BTreeSet<面の番号>) -> Self {
        let mut 選んだ面かlist = vec![false; 入力.面list().len()];
        面の選択.iter().for_each(|面| 選んだ面かlist[面.添字()] = true);
        Self {
            隣接表: メッシュの隣接表::from位相つきのメッシュ(入力),
            選んだ面かlist,
        }
    }

    // @explain 面が選んだ面か。
    pub(super) fn 選んだ面か(&self, 面: 面の番号) -> bool {
        self.選んだ面かlist[面.添字()]
    }

    // @explain @contract 頂点を角に持つ面。入力のメッシュの隣接表の順である。
    pub(super) fn 頂点を角に持つ面list(&self, 頂点: 頂点の番号) -> &[頂点を角に持つ面] {
        self.隣接表.頂点を角に持つ面list(頂点)
    }

    // @explain 辺が縁の辺なら、辺に隣り合う選んだ面1つ(面の中の辺の向きを含む)。縁の辺でなければ無し。
    pub(super) fn find縁の辺の選んだ側(&self, 辺: 辺の番号) -> Option<辺に隣り合う面> {
        let mut 選んだ側list = self.隣接表.辺に隣り合う面list(辺).iter().filter(|隣| self.選んだ面か(隣.面()));
        match (選んだ側list.next(), 選んだ側list.next()) {
            (Some(選んだ側), None) => Some(*選んだ側),
            _ => None,
        }
    }

    // @explain @contract 辺に隣り合う、選んでいない面。隣接表の順である。
    pub(super) fn 辺に隣り合う選んでいない面list(&self, 辺: 辺の番号) -> Vec<面の番号> {
        self.隣接表.辺に隣り合う面list(辺).iter().map(|隣| 隣.面()).filter(|面| !self.選んだ面か(*面)).collect()
    }
}
