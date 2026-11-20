//! 面の変位補間: 補間用の三角形と許容距離と探索範囲を、同じ入力から1回だけ作って保持する値。
//! 識別子の対応付けは呼び出し側が先に行い、この値では位置による補間だけを行う。

use std::collections::HashMap;

use blitz_design::{MEntity, MValueObject, M不変Data};
use blitz_math::{ローカル, 位置, 変位};

use super::写し直しの距離def::写し直しの距離;
use super::変位を持つ三角形def::変位を持つ三角形;
use super::座標軸に沿った箱def::座標軸に沿った箱;
use super::最近点の変位def::最近点の変位;
use super::{記録した面, 記録した頂点};
use crate::メッシュの頂点;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct 面の変位補間 {
    三角形list: Vec<変位を持つ三角形>,
    許容距離: 写し直しの距離,
    範囲: Option<座標軸に沿った箱>,
}

impl M不変Data for 面の変位補間 {}
impl MValueObject for 面の変位補間 {}

impl 面の変位補間 {
    pub(super) fn from頂点と面(頂点list: &[記録した頂点], 面list: &[記録した面], 今の頂点list: &[メッシュの頂点]) -> Self {
        let 頂点map: HashMap<_, _> = 頂点list.iter().map(|頂点| (頂点.識別子(), 頂点)).collect();
        let 今の位置map: HashMap<_, _> = 今の頂点list.iter().map(|頂点| (頂点.識別子(), 頂点.位置())).collect();
        let mut 三角形list = Vec::new();
        for 面 in 面list {
            let 元の角list: Vec<_> = 面.角の頂点list().iter().filter_map(|角| 頂点map.get(角).copied()).collect();
            let 今の角list: Option<Vec<_>> = 面.角の頂点list().iter().map(|角| 今の位置map.get(角).copied()).collect();
            let 角list = 今の角list.unwrap_or_else(|| 元の角list.iter().map(|頂点| 頂点.動かす前の位置()).collect());
            let Some((最初の位置, 残りの位置list)) = 角list.split_first() else {
                continue;
            };
            let Some((最初の頂点, 残りの頂点list)) = 元の角list.split_first() else {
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
        let 範囲 = 座標軸に沿った箱::from位置list(三角形list.iter().flat_map(|三角形| 三角形.角list().iter().copied()));
        // 許容距離は、張り直した面ではなく、動かす前の全頂点を囲む箱から決める。
        let 元の範囲 = 座標軸に沿った箱::from位置list(頂点list.iter().map(|頂点| 頂点.動かす前の位置()));
        let 許容距離 = 元の範囲.map_or_else(写し直しの距離::zero, |範囲| 範囲.calc対角線の距離().calc比で伸ばした距離(0.0001));
        Self { 三角形list, 許容距離, 範囲 }
    }

    pub(super) fn calc変位(&self, 対象: 位置<ローカル>) -> 変位<ローカル> {
        if !self.範囲.is_some_and(|範囲| 範囲.許容距離内にあるか(対象, self.許容距離)) {
            return 変位::零();
        }
        let mut 最近点: Option<最近点の変位> = None;
        // 面の順と扇の順を保ち、より近い候補が見つかったときだけ置き換えることで、同じ距離の場合は先の候補を残す。
        for 三角形 in &self.三角形list {
            let 候補 = 三角形.calc最近点の距離と変位(対象);
            if 最近点.as_ref().is_none_or(|最近点| 候補.距離() < 最近点.距離()) {
                最近点 = Some(候補);
            }
        }
        match 最近点 {
            Some(最近点) if 最近点.距離() <= self.許容距離 => 最近点.変位(),
            Some(_) | None => 変位::零(),
        }
    }
}
