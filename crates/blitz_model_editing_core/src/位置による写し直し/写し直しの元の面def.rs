//! 写し直しの元の面: 記録した面1つを扇形に分けた、角の値を持つ三角形の列と、その面の法線。面の角の値補間が、一番近い元の面を決めた後に、その面の上だけで値を混ぜるために持つ。

use blitz_design::M不変Data;
use blitz_math::{ローカル, 位置, 方向};

use super::三角形の通し番号def::三角形の通し番号;
use super::値を持つ三角形def::値を持つ三角形;
use super::最近点の候補def::最近点の候補;
use super::面の上で混ぜる値;
use crate::位相つきのメッシュの形::try_calc角の位置listの法線;

// 写し直しの元の面とは、記録した面1つを最初の角から扇形に分けた三角形のうち面積が零でないものの列と、面の全部の角から求めた法線(面積が零なら無い)の組のことである。
// 三角形の角の値は、元の面の面の角の値であり、別の面の値を混ぜない。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 写し直しの元の面<'a, 値> {
    三角形list: Vec<値を持つ三角形<'a, 値>>,
    法線: Option<方向<ローカル>>,
}

impl<値: Clone> M不変Data for 写し直しの元の面<'_, 値> {}

impl<'a, 値: 面の上で混ぜる値> 写し直しの元の面<'a, 値> {
    // 角の位置と、同じ順の角の値から、元の面を作る。三角形の通し番号は、最初の通し番号の添字から、作った三角形の順に振る。前提: 角の位置と角の値は同じ数で、3つ以上ある。
    pub(super) fn from角の位置と値(角の位置list: &[位置<ローカル>], 角の値list: &'a [値], 最初の通し番号の添字: usize) -> Self {
        assert!(角の位置list.len() == 角の値list.len(), "元の面の角の位置と角の値は同じ数である不変条件が破れている");
        let (Some((最初の位置, 残りの位置list)), Some((最初の値, 残りの値list))) = (角の位置list.split_first(), 角の値list.split_first()) else {
            panic!("元の面の角は3つ以上である不変条件が破れている: 角が無い");
        };
        let mut 三角形list = Vec::with_capacity(残りの位置list.len().saturating_sub(1));
        for (位置の組, 値の組) in 残りの位置list.windows(2).zip(残りの値list.windows(2)) {
            let 角list = [*最初の位置, 位置の組[0], 位置の組[1]];
            let 値list = [最初の値, &値の組[0], &値の組[1]];
            let 通し番号 = 三角形の通し番号::from添字(最初の通し番号の添字 + 三角形list.len());
            if let Some(三角形) = 値を持つ三角形::from角と値と通し番号(角list, 値list, 通し番号) {
                三角形list.push(三角形);
            }
        }
        Self {
            三角形list,
            法線: try_calc角の位置listの法線(角の位置list).ok(),
        }
    }

    // 面積が零でない三角形の列。通し番号の順である。
    pub(super) fn 三角形list(&self) -> &[値を持つ三角形<'a, 値>] {
        &self.三角形list
    }

    // 今の面の法線とこの面の法線の内積が負(表と裏が逆)か。どちらかの法線が無い(面積が零)ときは、向きを比べられないので逆でないとする。
    pub(super) fn 表と裏が逆か(&self, 今の面の法線: Option<方向<ローカル>>) -> bool {
        match (self.法線, 今の面の法線) {
            (Some(元の法線), Some(今の法線)) => 元の法線.内積(&今の法線) < 0.0,
            (None, _) | (_, None) => false,
        }
    }

    // 対象の位置に一番近い、この面の三角形の上の点の重心座標で、三角形の角の値を混ぜた値。範囲の外は最近点へ寄せる。同じ距離なら通し番号の小さい三角形を採る。三角形が無ければ無い。
    pub(super) fn calc位置の値(&self, 対象: 位置<ローカル>) -> Option<値> {
        let mut 最近点: Option<最近点の候補<'a, 値>> = None;
        for 三角形 in &self.三角形list {
            let 候補 = 三角形.calc最近点(対象);
            if 最近点.as_ref().is_none_or(|最近点| 候補.より優先するか(最近点)) {
                最近点 = Some(候補);
            }
        }
        最近点.map(|最近点| 最近点.calc値())
    }
}
