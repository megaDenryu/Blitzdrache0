//! @explain 控えた面から離れた位置と、面が無いときの値の選び方。

use blitz_design::M不変Data;
use blitz_math::{ローカル, 位置};

use super::三角形の索引def::三角形の索引;
use super::座標軸に沿った箱def::座標軸に沿った箱;
use super::距離の2乗def::距離の2乗;
use super::面の上で混ぜる値;

const 許容距離の比: f64 = 0.0001;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum 範囲の外の扱い<値> {
    控えの範囲から遠ければ既定の値 { 既定の値: 値 },
    一番近い面の値 { 面が無いときの値: 値 },
}

impl<値: Clone> M不変Data for 範囲の外の扱い<値> {}

impl<値> 範囲の外の扱い<値> {
    pub(super) fn 既定の値(&self) -> &値 {
        match self {
            Self::控えの範囲から遠ければ既定の値 { 既定の値 } => 既定の値,
            Self::一番近い面の値 { 面が無いときの値 } => 面が無いときの値,
        }
    }
}

impl<値: Clone> 範囲の外の扱い<値> {
    pub(super) fn calc許容距離の2乗(&self, 控えた位置list: impl Iterator<Item = 位置<ローカル>>) -> Option<距離の2乗> {
        match self {
            Self::控えの範囲から遠ければ既定の値 { .. } => {
                // @contract @purpose 許容距離は張り直した面でなく、控えた全頂点を囲む箱から決める。
                let 元の範囲 = 座標軸に沿った箱::from位置list(控えた位置list);
                Some(元の範囲.map_or_else(距離の2乗::zero, |範囲| 範囲.calc対角線の距離の2乗().calc比で伸ばした距離の2乗(許容距離の比)))
            }
            Self::一番近い面の値 { .. } => None,
        }
    }

    pub(super) fn calc値<元の値: 面の上で混ぜる値<写し直した値 = 値>>(&self, 対象: 位置<ローカル>, 索引: &三角形の索引<'_, 元の値>, 許容距離の2乗: Option<距離の2乗>) -> 値 {
        let Some(範囲) = 索引.範囲() else {
            return self.既定の値().clone();
        };
        if let Some(許容距離の2乗) = 許容距離の2乗
            && !範囲.許容距離の2乗以内にあるか(対象, 許容距離の2乗)
        {
            return self.既定の値().clone();
        }
        let mut 最近点 = None;
        索引.find最近点(対象, &mut 最近点);
        match 最近点 {
            Some(最近点) if 許容距離の2乗.is_none_or(|許容距離の2乗| 最近点.距離の2乗() <= 許容距離の2乗) => 最近点.calc値(),
            Some(_) | None => self.既定の値().clone(),
        }
    }
}
