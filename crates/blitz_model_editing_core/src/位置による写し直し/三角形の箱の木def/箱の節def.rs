//! 箱の節: 三角形の箱の木の節1つ。葉は木の通し番号の列の範囲を持ち、分けた箱は2つの子の節の添字を持つ。

use std::ops::Range;

use super::super::三角形の通し番号def::三角形の通し番号;
use super::super::値を持つ三角形def::値を持つ三角形;
use super::super::座標軸に沿った箱def::座標軸に沿った箱;
use super::super::面の上で混ぜる値;

// 葉の箱が持つ三角形の数の上限。これを超える三角形の列は、最長の軸の中央の順で二分する。
const 葉の三角形の数の上限: usize = 4;

// 木の節1つ。葉は通し番号の列の範囲を、分けた箱は2つの子の節の添字を持つ。子の節は親の節より前にある。
#[derive(Debug, Clone, PartialEq)]
pub(super) enum 箱の節 {
    三角形を持つ箱 { 範囲: 座標軸に沿った箱, 通し番号の範囲: Range<usize> },
    分けた箱 { 範囲: 座標軸に沿った箱, 子の添字list: [usize; 2] },
}

impl 箱の節 {
    pub(super) fn 範囲(&self) -> 座標軸に沿った箱 {
        match self {
            Self::三角形を持つ箱 { 範囲, .. } | Self::分けた箱 { 範囲, .. } => *範囲,
        }
    }

    // 通し番号の列の一部(1つ以上)の三角形を囲む節を、子の節から先に節の列へ足し、足した節の添字を返す。列はその場で並べ替える。最初の添字は、この一部が木の通し番号の列の中で始まる位置である。
    pub(super) fn 足した節の添字<'a, 値: 面の上で混ぜる値>(三角形list: &[値を持つ三角形<'a, 値>], 通し番号list: &mut [三角形の通し番号], 最初の添字: usize, 節list: &mut Vec<Self>) -> usize {
        let Some((先頭, 残り)) = 通し番号list.split_first() else {
            panic!("節は1つ以上の三角形を囲む不変条件が破れている");
        };
        let 範囲 = 残り.iter().fold(三角形list[先頭.添字()].範囲(), |範囲, 番号| 範囲.囲む(三角形list[番号.添字()].範囲()));
        let 節 = if 通し番号list.len() <= 葉の三角形の数の上限 {
            Self::三角形を持つ箱 {
                範囲,
                通し番号の範囲: 最初の添字..最初の添字 + 通し番号list.len(),
            }
        } else {
            let 軸 = 範囲.calc最長の軸();
            let 中央 = 通し番号list.len() / 2;
            通し番号list.select_nth_unstable_by(中央, |左, 右| 三角形list[左.添字()].範囲().calc軸の中央(軸).total_cmp(&三角形list[右.添字()].範囲().calc軸の中央(軸)));
            // 三角形の数が葉の上限を超えているので、中央は2以上で、左右の列はどちらも1つ以上の三角形を持つ。
            let (左の列, 右の列) = 通し番号list.split_at_mut(中央);
            let 左 = Self::足した節の添字(三角形list, 左の列, 最初の添字, 節list);
            let 右 = Self::足した節の添字(三角形list, 右の列, 最初の添字 + 中央, 節list);
            Self::分けた箱 { 範囲, 子の添字list: [左, 右] }
        };
        節list.push(節);
        節list.len() - 1
    }
}
