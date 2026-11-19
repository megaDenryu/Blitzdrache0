//! 記録した面の三角形分割: 記録の頂点と面と今の位置から、変位を持つ三角形listを作る独立した計算。
//! 面の角が全部今のメッシュにあるかを面ごとに決め、同じ面の中で今の位置と記録の位置を混ぜない。

use std::collections::HashMap;

use blitz_design::MEntity;

use super::変位を持つ三角形def::変位を持つ三角形;
use super::{記録した頂点, 記録した面};
use crate::メッシュの頂点;

// 記録した面の順と扇の順を保持し、面積がほぼ零の三角形を除いたlistを返す。
pub(super) fn calc三角形list(頂点list: &[記録した頂点], 面list: &[記録した面], 今の頂点list: &[メッシュの頂点]) -> Vec<変位を持つ三角形> {
    let 記録map: HashMap<_, _> = 頂点list.iter().map(|頂点| (頂点.識別子(), 頂点)).collect();
    let 今の位置map: HashMap<_, _> = 今の頂点list.iter().map(|頂点| (頂点.識別子(), 頂点.位置())).collect();
    let mut 三角形list = Vec::new();
    for 面 in 面list {
        let 記録した角list: Vec<_> = 面.角の頂点list().iter().filter_map(|角| 記録map.get(角).copied()).collect();
        let 今の角list: Option<Vec<_>> = 面.角の頂点list().iter().map(|角| 今の位置map.get(角).copied()).collect();
        let 角list = 今の角list.unwrap_or_else(|| 記録した角list.iter().map(|頂点| 頂点.動かす前の位置()).collect());
        let Some((最初の位置, 残りの位置list)) = 角list.split_first() else {
            continue;
        };
        let Some((最初の頂点, 残りの頂点list)) = 記録した角list.split_first() else {
            continue;
        };
        for (位置の組, 頂点の組) in 残りの位置list.windows(2).zip(残りの頂点list.windows(2)) {
            let 角list = [*最初の位置, 位置の組[0], 位置の組[1]];
            let 変位list = [最初の頂点.変位(), 頂点の組[0].変位(), 頂点の組[1].変位()];
            if let Some(三角形) = 変位を持つ三角形::from角と変位(角list, 変位list) {
                三角形list.push(三角形);
            }
        }
    }
    三角形list
}
