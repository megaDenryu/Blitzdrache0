//! @explain 面のつながり: メッシュの面を、つないだ面の組へ分ける素集合(union-find)。箱の6方向への投影が島をまとめるときと、UV のつながりの島を分けるとき(`uvのつながりの島.rs`)に使う。どちらも面と辺の位相だけを読むので、メッシュの形のモジュールに置く。

use super::面の番号;

// @explain 面のつながりとは、メッシュの面を、つないだ面どうしが同じ組になるように分けた、面ごとの親の列のことである(素集合のデータ構造)。島をまとめる計算と島を分ける計算の中でだけ使い、計算が終われば捨てる。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 面のつながり {
    親list: Vec<usize>,
}

impl 面のつながり {
    // @explain どの面もほかの面とつながっていない状態。
    pub(crate) fn from面の数(面の数: usize) -> Self {
        Self { 親list: (0..面の数).collect() }
    }

    // @explain @contract 2つの面を同じ組にする。組の代表は、番号の小さい方の代表である。
    pub(crate) fn set面をつなぐ(&mut self, 面: 面の番号, 他の面: 面の番号) {
        let (根, 他の根) = (self.find根(面.添字()), self.find根(他の面.添字()));
        let (小さい根, 大きい根) = (根.min(他の根), 根.max(他の根));
        self.親list[大きい根] = 小さい根;
    }

    // @explain @purpose 面が入っている組の代表の面。たどった道を縮めて、次からの探索を速くする。
    pub(crate) fn find組の代表(&mut self, 面: 面の番号) -> 面の番号 {
        面の番号::from添字(self.find根(面.添字()))
    }

    fn find根(&mut self, 添字: usize) -> usize {
        let mut 今 = 添字;
        while self.親list[今] != 今 {
            let 親 = self.親list[今];
            self.親list[今] = self.親list[親];
            今 = 親;
        }
        今
    }
}
