//! 記録した面を今の位置で張った索引と、記録の全頂点から決まる許容距離。

use std::collections::HashMap;

use blitz_design::{MEntity, M不変Data};
use blitz_math::{ローカル, 位置};

use super::三角形の箱の木def::三角形の箱の木;
use super::三角形の通し番号def::三角形の通し番号;
use super::値を持つ三角形def::値を持つ三角形;
use super::写し直しの距離def::写し直しの距離;
use super::座標軸に沿った箱def::座標軸に沿った箱;
use super::{範囲の外の扱い, 記録した値の頂点, 面の上で混ぜる値};
use crate::{メッシュの頂点, 記録した面};

const 許容距離の比: f64 = 0.0001;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct 面の値補間<'a, 値> {
    索引: Option<三角形の箱の木<'a, 値>>,
    許容距離: 写し直しの距離,
}

impl<値: Clone> M不変Data for 面の値補間<'_, 値> {}

impl<'a, 値: 面の上で混ぜる値> 面の値補間<'a, 値> {
    pub(super) fn from頂点と面(頂点list: &[記録した値の頂点<'a, 値>], 面list: &[記録した面], 今の頂点list: &[メッシュの頂点]) -> Self {
        let 頂点map: HashMap<_, _> = 頂点list.iter().map(|頂点| (頂点.識別子(), 頂点)).collect();
        let 今の位置map: HashMap<_, _> = 今の頂点list.iter().map(|頂点| (頂点.識別子(), 頂点.位置())).collect();
        let mut 三角形list = Vec::new();
        for 面 in 面list {
            let 元の角list: Vec<_> = 面.角の頂点list().iter().filter_map(|角| 頂点map.get(角).copied()).collect();
            let 今の角list: Option<Vec<_>> = 面.角の頂点list().iter().map(|角| 今の位置map.get(角).copied()).collect();
            let 角list = 今の角list.unwrap_or_else(|| 元の角list.iter().map(|頂点| 頂点.位置()).collect());
            let Some((最初の位置, 残りの位置list)) = 角list.split_first() else {
                continue;
            };
            let Some((最初の頂点, 残りの頂点list)) = 元の角list.split_first() else {
                continue;
            };
            for (位置の組, 頂点の組) in 残りの位置list.windows(2).zip(残りの頂点list.windows(2)) {
                let 角list = [*最初の位置, 位置の組[0], 位置の組[1]];
                let 角の値list = [最初の頂点.値(), 頂点の組[0].値(), 頂点の組[1].値()];
                let 通し番号 = 三角形の通し番号::from添字(三角形list.len());
                if let Some(三角形) = 値を持つ三角形::from角と値と通し番号(角list, 角の値list, 通し番号) {
                    三角形list.push(三角形);
                }
            }
        }
        // 許容距離は張り直した面でなく、記録した全頂点を囲む箱から決める。
        let 元の範囲 = 座標軸に沿った箱::from位置list(頂点list.iter().map(|頂点| 頂点.位置()));
        let 許容距離 = 元の範囲.map_or_else(写し直しの距離::zero, |範囲| 範囲.calc対角線の距離().calc比で伸ばした距離(許容距離の比));
        Self {
            索引: 三角形の箱の木::from三角形list(三角形list),
            許容距離,
        }
    }

    pub(super) fn calc値(&self, 対象: 位置<ローカル>, 範囲の外: &範囲の外の扱い<値>) -> 値 {
        let Some(索引) = &self.索引 else {
            return 範囲の外.既定の値().clone();
        };
        if let 範囲の外の扱い::記録の範囲から遠ければ既定の値 { 既定の値 } = 範囲の外 {
            if !索引.範囲().許容距離内にあるか(対象, self.許容距離) {
                return 既定の値.clone();
            }
        }
        let mut 最近点 = None;
        索引.find最近点(対象, &mut 最近点);
        match 最近点 {
            Some(最近点) => match 範囲の外 {
                範囲の外の扱い::記録の範囲から遠ければ既定の値 { 既定の値 } => {
                    if 最近点.距離() <= self.許容距離 {
                        最近点.calc値()
                    } else {
                        既定の値.clone()
                    }
                }
                範囲の外の扱い::一番近い面の値 { .. } => 最近点.calc値(),
            },
            None => 範囲の外.既定の値().clone(),
        }
    }
}
