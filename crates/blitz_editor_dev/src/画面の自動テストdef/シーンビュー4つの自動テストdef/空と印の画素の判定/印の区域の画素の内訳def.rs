//! @explain @purpose 印の区域の画素の内訳: 注視点の印の判定が破れたときに、原因を決めるために失敗の説明へ添える、真上のシーンビューの矩形の画素の数え上げ。判定には使わない。
//! 矩形の全体で印の色に近い画素を数えるのは、印が中央の区域の外へずれたのか、どこにも描かれていないのかを分けるためである。中央の区域で多い色を3つ書くのは、印の色の範囲から外れた色で描かれたのか、印が無いのかを分けるためである。

use std::collections::BTreeMap;

use blitz_design::{M不変Data, M観測結果};

/// @explain 中央の区域で多い色として書く色の数。
const 書く色の数: usize = 3;

/// @explain 印の区域の画素の内訳とは、矩形の全体で印の色に近い画素の数と、中央の区域で多い色の上位3つ(多い順)とその画素の数の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 印の区域の画素の内訳 {
    矩形の全体の印の色の数: usize,
    中央の区域の多い色: Vec<([u8; 3], usize)>,
}

impl M不変Data for 印の区域の画素の内訳 {}
impl M観測結果 for 印の区域の画素の内訳 {}

impl 印の区域の画素の内訳 {
    /// @explain @contract 矩形の全体で印の色に近い画素の数と、中央の区域の画素の色の列から作る。数が同じ色は赤緑青の小さい順に並べ、同じ画像から同じ内訳を作る。
    pub(crate) fn from数と中央の区域の色(矩形の全体の印の色の数: usize, 中央の区域の色: impl Iterator<Item = [u8; 3]>) -> Self {
        let mut 色ごとの数: BTreeMap<[u8; 3], usize> = BTreeMap::new();
        for 色 in 中央の区域の色 {
            *色ごとの数.entry(色).or_default() += 1;
        }
        let mut 多い順: Vec<([u8; 3], usize)> = 色ごとの数.into_iter().collect();
        多い順.sort_by(|(_, 左の数), (_, 右の数)| 右の数.cmp(左の数));
        多い順.truncate(書く色の数);
        Self {
            矩形の全体の印の色の数,
            中央の区域の多い色: 多い順,
        }
    }

    pub(crate) fn 説明(&self) -> String {
        let 多い色: Vec<String> = self.中央の区域の多い色.iter().map(|(色, 数)| format!("{色:?}が{数}画素")).collect();
        format!("矩形の全体で印の色に近い画素は{}画素、中央の区域で多い色は{}", self.矩形の全体の印の色の数, 多い色.join("・"))
    }
}
