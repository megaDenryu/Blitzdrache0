//! 控えた面を今の位置で張った索引と、控えた全頂点から決まる許容距離の2乗。

use std::collections::HashMap;

use blitz_design::MEntity;
use blitz_math::{ローカル, 位置};

use super::三角形の箱の木def::三角形の箱の木;
use super::三角形の通し番号def::三角形の通し番号;
use super::値を持つ三角形def::値を持つ三角形;
use super::距離の2乗def::距離の2乗;
use super::{控えた値の頂点, 範囲の外の扱い, 面の上で混ぜる値};
use crate::{メッシュの頂点, 控えた面};

#[derive(Debug, Clone, PartialEq)]
pub(super) struct 面の値補間<'a, 値> {
    索引: Option<三角形の箱の木<'a, 値>>,
    許容距離の2乗: Option<距離の2乗>,
}

impl<'a, 値: 面の上で混ぜる値> 面の値補間<'a, 値> {
    pub(super) fn from頂点と面(頂点list: &[控えた値の頂点<'a, 値>], 面list: &[控えた面], 今の頂点list: &[メッシュの頂点], 範囲の外: &範囲の外の扱い<値::写し直した値>) -> Self {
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
        let 許容距離の2乗 = 範囲の外.calc許容距離の2乗(頂点list.iter().map(|頂点| 頂点.位置()));
        Self {
            索引: 三角形の箱の木::from三角形list(三角形list),
            許容距離の2乗,
        }
    }

    pub(super) fn calc値(&self, 対象: 位置<ローカル>, 範囲の外: &範囲の外の扱い<値::写し直した値>) -> 値::写し直した値 {
        範囲の外.calc値(対象, self.索引.as_ref(), self.許容距離の2乗)
    }
}
