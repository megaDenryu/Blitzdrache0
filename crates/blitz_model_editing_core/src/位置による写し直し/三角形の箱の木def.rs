//! @explain 最長の軸の中央値で三角形を二分し、丸め誤差の余裕を見込んだ箱までの距離で探索対象を絞る木。三角形そのものは持たず、三角形の通し番号で指す。
//! 値を持つ三角形の列と UV の三角形の列は、同じ木の構築と探索を使う。

#[path = "三角形の箱の木def/三角形の番号と箱def.rs"]
mod 三角形の番号と箱def;
#[path = "三角形の箱の木def/箱のノードdef.rs"]
mod 箱のノードdef;

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置};

use super::値を持つ三角形list::{UVの三角形List, 三角形の通し番号, 値を持つ三角形List};
use super::座標軸に沿った箱def::座標軸に沿った箱;
use super::最近点の候補def::最近点の候補;
use super::距離の2乗def::距離の2乗;
use super::面の上で混ぜる値;
use 三角形の番号と箱def::三角形の番号と箱;
use 箱のノードdef::箱のノード;

/// @explain @purpose 三角形の箱の木とは、三角形の通し番号の列を、葉の箱ごとに連続した範囲へ並べ替えて1本に持ち、箱のノードを1本の列に持つ木のことである。根は `ノードlist` の最後の要素である。
/// ノードと通し番号を1本ずつの列に持つのは、木を作るときにノードごとに列と箱を確保しないためである。木を分けるときは、三角形ごとの番号と箱を先に1本の列へ集めてから並べ替える。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 三角形の箱の木 {
    ノードlist: Vec<箱のノード>,
    通し番号list: Vec<三角形の通し番号>,
}

impl M不変Data for 三角形の箱の木 {}
impl MValueObject for 三角形の箱の木 {}

impl 三角形の箱の木 {
    // @explain 三角形が1つも無ければ木を持たない。
    pub(super) fn from三角形list<'a, 値: 面の上で混ぜる値>(三角形list: &値を持つ三角形List<'a, 値>) -> Option<Self> {
        Self::from番号と箱(三角形list.iter通し番号().map(|番号| 三角形の番号と箱::from通し番号と箱(番号, 三角形list.三角形を囲む箱(番号))))
    }

    pub(super) fn from_uvの三角形list(三角形list: &UVの三角形List) -> Option<Self> {
        Self::from番号と箱(三角形list.iter通し番号().map(|番号| 三角形の番号と箱::from通し番号と箱(番号, 三角形list.三角形を囲む箱(番号))))
    }

    fn from番号と箱(番号と箱: impl Iterator<Item = 三角形の番号と箱>) -> Option<Self> {
        let mut 番号と箱list: Vec<_> = 番号と箱.collect();
        if 番号と箱list.is_empty() {
            return None;
        }
        let mut ノードlist = Vec::with_capacity(番号と箱list.len() / 2 + 1);
        箱のノード::ノードlistへ足す(&mut 番号と箱list, 0, &mut ノードlist);
        let 通し番号list = 番号と箱list.iter().map(三角形の番号と箱::通し番号).collect();
        Some(Self { ノードlist, 通し番号list })
    }

    pub(super) fn 範囲(&self) -> 座標軸に沿った箱 {
        self.根().範囲()
    }

    fn 根(&self) -> &箱のノード {
        match self.ノードlist.last() {
            Some(根) => 根,
            None => panic!("木は三角形が1つ以上あるときだけ作るので、ノードは1つ以上あるという不変条件が破れている"),
        }
    }

    // @contract 三角形の列は、木を作ったときの列である。
    pub(super) fn find最近点<'a, 値: 面の上で混ぜる値>(&self, 三角形list: &値を持つ三角形List<'a, 値>, 対象: 位置<ローカル>, 最近点: &mut Option<最近点の候補<'a, 値>>) {
        self.三角形を近い箱から順に調べる(対象, 最近点.as_ref().map(最近点の候補::距離の2乗), &mut |番号| {
            三角形list.find通し番号の三角形の最近点([番号], 対象, 最近点);
            最近点.as_ref().map(最近点の候補::距離の2乗)
        });
    }

    pub(super) fn 三角形を近い箱から順に調べる(&self, 対象: 位置<ローカル>, mut 一番近い距離の2乗: Option<距離の2乗>, 三角形を調べる: &mut impl FnMut(三角形の通し番号) -> Option<距離の2乗>) {
        self.ノードの三角形を調べる(self.根(), 対象, &mut 一番近い距離の2乗, 三角形を調べる);
    }

    fn ノードの三角形を調べる(
        &self, ノード: &箱のノード, 対象: 位置<ローカル>, 一番近い距離の2乗: &mut Option<距離の2乗>, 三角形を調べる: &mut impl FnMut(三角形の通し番号) -> Option<距離の2乗>
    ) {
        if 一番近い距離の2乗.is_some_and(|一番近い| ノード.範囲().calc距離の2乗の下限(対象) > 一番近い) {
            return;
        }
        match ノード {
            箱のノード::三角形を持つ箱 { 通し番号の範囲, .. } => {
                for 番号 in &self.通し番号list[通し番号の範囲.clone()] {
                    *一番近い距離の2乗 = 三角形を調べる(*番号);
                }
            }
            箱のノード::分けた箱 { 子の添字list, .. } => {
                let [左, 右] = 子の添字list.map(|添字| &self.ノードlist[添字]);
                let 探索順 = if 左.範囲().calc距離の2乗の下限(対象) <= 右.範囲().calc距離の2乗の下限(対象) {
                    [左, 右]
                } else {
                    [右, 左]
                };
                for 子 in 探索順 {
                    self.ノードの三角形を調べる(子, 対象, 一番近い距離の2乗, 三角形を調べる);
                }
            }
        }
    }
}
