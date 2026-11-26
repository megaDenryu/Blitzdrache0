//! 最長の軸の中央値で三角形を二分し、丸めの余裕を含む箱の距離で探索する箱を絞る木。三角形そのものは持たず、三角形の通し番号で指す。
//! 三角形は `三角形の索引` が持つ値を持つ三角形Listにあり、木を作った列と同じ列を渡して探索する。番号から三角形を読むのは列であり、木は番号を並べ替えるだけである。
//! UV の写し直し(面の角の値補間)は、UVの三角形Listから同じ形の木を作り、葉の三角形を呼び手に調べさせて探す(`uvの三角形の探索.rs`)。

#[path = "三角形の箱の木def/三角形の番号と箱def.rs"]
mod 三角形の番号と箱def;
#[path = "三角形の箱の木def/箱のノードdef.rs"]
mod 箱のノードdef;
#[path = "三角形の箱の木def/uvの三角形の探索.rs"]
mod uvの三角形の探索;

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置};

use super::値を持つ三角形listdef::{三角形の通し番号, 値を持つ三角形List};
use super::座標軸に沿った箱def::座標軸に沿った箱;
use super::最近点の候補def::最近点の候補;
use super::面の上で混ぜる値;
use 三角形の番号と箱def::三角形の番号と箱;
use 箱のノードdef::箱のノード;

/// 三角形の箱の木とは、三角形の通し番号の列を、葉の箱ごとに連続した範囲へ並べ替えて1本に持ち、箱のノードを1本の列に持つ木のことである。根はノード列の最後のノードである。
/// ノードと通し番号を1本ずつの列に持つのは、木を作るときにノードごとに列と箱を確保しないためである。木を分けるときは、三角形ごとの番号と箱を先に1本の列へ写し、その列を並べ替える。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 三角形の箱の木 {
    ノードlist: Vec<箱のノード>,
    通し番号list: Vec<三角形の通し番号>,
}

impl M不変Data for 三角形の箱の木 {}
impl MValueObject for 三角形の箱の木 {}

impl 三角形の箱の木 {
    // 三角形が1つも無ければ木を持たない。
    pub(super) fn from三角形list<'a, 値: 面の上で混ぜる値>(三角形list: &値を持つ三角形List<'a, 値>) -> Option<Self> {
        let mut 箱list: Vec<三角形の番号と箱> = 三角形list.iter通し番号().map(|番号| 三角形の番号と箱::from通し番号と箱(番号, 三角形list.三角形を囲む箱(番号))).collect();
        if 箱list.is_empty() {
            return None;
        }
        let mut ノードlist = Vec::with_capacity(箱list.len() / 2 + 1);
        箱のノード::ノード列へ足す(&mut 箱list, 0, &mut ノードlist);
        let 通し番号list = 箱list.iter().map(三角形の番号と箱::通し番号).collect();
        Some(Self { ノードlist, 通し番号list })
    }

    pub(super) fn 範囲(&self) -> 座標軸に沿った箱 {
        self.根().範囲()
    }

    fn 根(&self) -> &箱のノード {
        match self.ノードlist.last() {
            Some(根) => 根,
            None => panic!("木は三角形が1つ以上あるときだけ作るので、節は1つ以上ある不変条件が破れている"),
        }
    }

    // 三角形の列は、木を作ったときの列である。
    pub(super) fn find最近点<'a, 値: 面の上で混ぜる値>(&self, 三角形list: &値を持つ三角形List<'a, 値>, 対象: 位置<ローカル>, 最近点: &mut Option<最近点の候補<'a, 値>>) {
        self.findノードの最近点(self.根(), 三角形list, 対象, 最近点);
    }

    fn findノードの最近点<'a, 値: 面の上で混ぜる値>(&self, ノード: &箱のノード, 三角形list: &値を持つ三角形List<'a, 値>, 対象: 位置<ローカル>, 最近点: &mut Option<最近点の候補<'a, 値>>) {
        // 同じ距離で通し番号が小さい三角形を見落とさないため、下限が今の最近点の距離の2乗を超える場合だけその箱の探索を省く。
        if 最近点.as_ref().is_some_and(|最近点| ノード.範囲().calc距離の2乗の下限(対象) > 最近点.距離の2乗()) {
            return;
        }
        match ノード {
            箱のノード::三角形を持つ箱 { 通し番号の範囲, .. } => {
                三角形list.find通し番号listの最近点(self.通し番号list[通し番号の範囲.clone()].iter().copied(), 対象, 最近点);
            }
            箱のノード::分けた箱 { 子の添字list, .. } => {
                let [左, 右] = 子の添字list.map(|添字| &self.ノードlist[添字]);
                let 探索順 = if 左.範囲().calc距離の2乗の下限(対象) <= 右.範囲().calc距離の2乗の下限(対象) {
                    [左, 右]
                } else {
                    [右, 左]
                };
                for 子 in 探索順 {
                    self.findノードの最近点(子, 三角形list, 対象, 最近点);
                }
            }
        }
    }
}
