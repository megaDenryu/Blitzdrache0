//! 最長の軸の中央の順で三角形を二分し、丸めの余裕を含む箱の距離で探索する箱を絞る木。三角形そのものは持たず、三角形の通し番号で指す。
//! 前提: 三角形の通し番号は、木へ渡した三角形の列の添字と同じである。三角形の列は `三角形の索引` が持ち、木と同じ列を渡して探索する。

#[path = "三角形の箱の木def/箱の節def.rs"]
mod 箱の節def;

use blitz_math::{ローカル, 位置};

use super::三角形の通し番号def::三角形の通し番号;
use super::値を持つ三角形def::値を持つ三角形;
use super::座標軸に沿った箱def::座標軸に沿った箱;
use super::最近点の候補def::最近点の候補;
use super::面の上で混ぜる値;
use 箱の節def::箱の節;

/// 三角形の箱の木とは、三角形の通し番号の列を、葉の箱ごとに連続した範囲へ並べ替えて1本に持ち、箱の節を1本の列に持つ木のことである。根は節の列の最後の節である。
/// 節と通し番号を1本ずつの列に持つのは、木を作るときに節ごとに列と箱を確保しないためである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 三角形の箱の木 {
    節list: Vec<箱の節>,
    通し番号list: Vec<三角形の通し番号>,
}

impl 三角形の箱の木 {
    // 三角形が1つも無ければ木を持たない。
    pub(super) fn from三角形list<'a, 値: 面の上で混ぜる値>(三角形list: &[値を持つ三角形<'a, 値>]) -> Option<Self> {
        if 三角形list.is_empty() {
            return None;
        }
        let mut 通し番号list: Vec<三角形の通し番号> = 三角形list.iter().map(値を持つ三角形::通し番号).collect();
        let mut 節list = Vec::with_capacity(三角形list.len() / 2 + 1);
        箱の節::足した節の添字(三角形list, &mut 通し番号list, 0, &mut 節list);
        Some(Self { 節list, 通し番号list })
    }

    pub(super) fn 範囲(&self) -> 座標軸に沿った箱 {
        self.根().範囲()
    }

    fn 根(&self) -> &箱の節 {
        match self.節list.last() {
            Some(根) => 根,
            None => panic!("木は三角形が1つ以上あるときだけ作るので、節は1つ以上ある不変条件が破れている"),
        }
    }

    // 三角形の列は、木を作ったときの列である。
    pub(super) fn find最近点<'a, 値: 面の上で混ぜる値>(&self, 三角形list: &[値を持つ三角形<'a, 値>], 対象: 位置<ローカル>, 最近点: &mut Option<最近点の候補<'a, 値>>) {
        self.find節の最近点(self.根(), 三角形list, 対象, 最近点);
    }

    fn find節の最近点<'a, 値: 面の上で混ぜる値>(&self, 節: &箱の節, 三角形list: &[値を持つ三角形<'a, 値>], 対象: 位置<ローカル>, 最近点: &mut Option<最近点の候補<'a, 値>>) {
        // 同じ距離で通し番号が小さい三角形を見落とさないため、下限が今の最近点の距離の2乗を超える場合だけその箱の探索を省く。
        if 最近点.as_ref().is_some_and(|最近点| 節.範囲().calc距離の2乗の下限(対象) > 最近点.距離の2乗()) {
            return;
        }
        match 節 {
            箱の節::三角形を持つ箱 { 通し番号の範囲, .. } => {
                for 番号 in &self.通し番号list[通し番号の範囲.clone()] {
                    let 候補 = 三角形list[番号.添字()].calc最近点(対象);
                    if 最近点.as_ref().is_none_or(|最近点| 候補.他より優先するか(最近点)) {
                        *最近点 = Some(候補);
                    }
                }
            }
            箱の節::分けた箱 { 子の添字list, .. } => {
                let [左, 右] = 子の添字list.map(|添字| &self.節list[添字]);
                let 探索順 = if 左.範囲().calc距離の2乗の下限(対象) <= 右.範囲().calc距離の2乗の下限(対象) {
                    [左, 右]
                } else {
                    [右, 左]
                };
                for 子 in 探索順 {
                    self.find節の最近点(子, 三角形list, 対象, 最近点);
                }
            }
        }
    }
}
