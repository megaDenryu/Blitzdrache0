//! 三角形の索引: 値を持つ三角形Listと、その三角形を箱で絞って探す木の組。
//! 三角形は列に1つだけ持ち、木は通し番号で指す。三角形を木と列の両方に持たないので、索引を作るときに三角形を複製しない。

use blitz_math::{ローカル, 位置};

use super::三角形の箱の木def::三角形の箱の木;
use super::値を持つ三角形listdef::値を持つ三角形List;
use super::座標軸に沿った箱def::座標軸に沿った箱;
use super::最近点の候補def::最近点の候補;
use super::面の上で混ぜる値;

/// 三角形の索引とは、値を持つ三角形Listと、その列を探す木の組のことである。三角形が1つも無ければ木を持たない。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 三角形の索引<'a, 値> {
    三角形list: 値を持つ三角形List<'a, 値>,
    木: Option<三角形の箱の木>,
}

impl<'a, 値: 面の上で混ぜる値> 三角形の索引<'a, 値> {
    pub(super) fn from三角形list(三角形list: 値を持つ三角形List<'a, 値>) -> Self {
        let 木 = 三角形の箱の木::from三角形list(&三角形list);
        Self { 三角形list, 木 }
    }

    // 全部の三角形を囲む箱。三角形が1つも無ければ None を返す。
    pub(super) fn 範囲(&self) -> Option<座標軸に沿った箱> {
        self.木.as_ref().map(三角形の箱の木::範囲)
    }

    // 索引が持つ三角形の列。
    pub(super) fn 三角形list(&self) -> &値を持つ三角形List<'a, 値> {
        &self.三角形list
    }

    // 対象の位置に一番近い三角形の最近点の候補を、最近点へ書き込む。三角形が1つも無ければ何もしない。
    pub(super) fn find最近点(&self, 対象: 位置<ローカル>, 最近点: &mut Option<最近点の候補<'a, 値>>) {
        if let Some(木) = &self.木 {
            木.find最近点(&self.三角形list, 対象, 最近点);
        }
    }
}
