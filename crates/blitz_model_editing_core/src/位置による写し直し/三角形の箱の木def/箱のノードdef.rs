//! @explain 箱のノード: 三角形の箱の木のノード1つ。葉は木の通し番号の列の範囲を持ち、分けた箱は2つの子ノードの添字を持つ。

use std::ops::Range;

use blitz_design::{MValueObject, M不変Data};

use super::super::座標軸に沿った箱def::座標軸に沿った箱;
use super::三角形の番号と箱def::三角形の番号と箱;

// @explain @contract 葉の箱が持つ三角形の数の上限。これを超える三角形の列は、最長の軸に沿った中央値で二分する。
const 葉の三角形の数の上限: usize = 4;

// @explain @contract 木のノード1つ。葉は通し番号の列の範囲を、分けた箱は2つの子ノードの添字を持つ。子ノードは親ノードより前にある。
#[derive(Debug, Clone, PartialEq)]
pub(super) enum 箱のノード {
    三角形を持つ箱 { 範囲: 座標軸に沿った箱, 通し番号の範囲: Range<usize> },
    分けた箱 { 範囲: 座標軸に沿った箱, 子の添字list: [usize; 2] },
}

impl M不変Data for 箱のノード {}
impl MValueObject for 箱のノード {}

impl 箱のノード {
    pub(super) fn 範囲(&self) -> 座標軸に沿った箱 {
        match self {
            Self::三角形を持つ箱 { 範囲, .. } | Self::分けた箱 { 範囲, .. } => *範囲,
        }
    }

    // @explain @contract 三角形の番号と箱の列の一部(1つ以上)の三角形を囲むノードを、子ノードから先に `ノードlist` へ足し、足したノードの添字を返す。列はその場で並べ替える。最初の添字は、この部分列が木の通し番号の列の中で始まる位置である。
    // 箱も中央も、並べ替える列の要素から読むので、三角形の列を飛び飛びに読まない。
    pub(super) fn ノードlistへ足す(番号と箱list: &mut [三角形の番号と箱], 最初の添字: usize, ノードlist: &mut Vec<Self>) -> usize {
        let Some((先頭, 残り)) = 番号と箱list.split_first() else {
            panic!("ノードは1つ以上の三角形を囲む不変条件が破れている");
        };
        let 範囲 = 残り.iter().fold(先頭.箱(), |範囲, 番号と箱| 範囲.囲む(番号と箱.箱()));
        let ノード = if 番号と箱list.len() <= 葉の三角形の数の上限 {
            Self::三角形を持つ箱 {
                範囲,
                通し番号の範囲: 最初の添字..最初の添字 + 番号と箱list.len(),
            }
        } else {
            let 軸 = 範囲.calc最長の軸();
            let 中央 = 番号と箱list.len() / 2;
            番号と箱list.select_nth_unstable_by(中央, |左, 右| 左.箱().calc軸の中央(軸).total_cmp(&右.箱().calc軸の中央(軸)));
            // @contract 三角形の数が葉の上限を超えているので、中央は2以上で、左右の列はどちらも1つ以上の三角形を持つ。
            let (左の列, 右の列) = 番号と箱list.split_at_mut(中央);
            let 左 = Self::ノードlistへ足す(左の列, 最初の添字, ノードlist);
            let 右 = Self::ノードlistへ足す(右の列, 最初の添字 + 中央, ノードlist);
            Self::分けた箱 { 範囲, 子の添字list: [左, 右] }
        };
        ノードlist.push(ノード);
        ノードlist.len() - 1
    }
}
