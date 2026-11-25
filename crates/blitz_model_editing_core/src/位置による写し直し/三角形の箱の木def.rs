//! 最長の軸の中央の順で三角形を二分し、丸めの余裕を含む箱の距離で探索する箱を絞る木。三角形そのものは持たず、三角形の通し番号で指す。
//! 前提: 三角形の通し番号は、木へ渡した三角形の列の添字と同じである。三角形の列は `三角形の索引` が持ち、木と同じ列を渡して探索する。

use blitz_math::{ローカル, 位置};

use super::三角形の通し番号def::三角形の通し番号;
use super::値を持つ三角形def::値を持つ三角形;
use super::座標軸に沿った箱def::座標軸に沿った箱;
use super::最近点の候補def::最近点の候補;
use super::面の上で混ぜる値;

// 葉の箱が持つ三角形の数の上限。これを超える三角形の列は、最長の軸の中央の順で二分する。
const 葉の三角形の数の上限: usize = 4;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum 三角形の箱の木 {
    三角形を持つ箱 { 範囲: 座標軸に沿った箱, 通し番号list: Vec<三角形の通し番号> },
    分けた箱 { 範囲: 座標軸に沿った箱, 子list: [Box<Self>; 2] },
}

impl 三角形の箱の木 {
    // 三角形が1つも無ければ木を持たない。
    pub(super) fn from三角形list<'a, 値: 面の上で混ぜる値>(三角形list: &[値を持つ三角形<'a, 値>]) -> Option<Self> {
        let mut 通し番号list = 三角形list.iter().map(|三角形| 三角形.通し番号());
        let 先頭 = 通し番号list.next()?;
        Some(Self::from先頭と残り(三角形list, 先頭, 通し番号list.collect()))
    }

    // 先頭の三角形と残りの三角形から木を作る。三角形が1つ以上あることを引数で示すので、空の葉も空の子も作れない。
    fn from先頭と残り<'a, 値: 面の上で混ぜる値>(三角形list: &[値を持つ三角形<'a, 値>], 先頭: 三角形の通し番号, 残り: Vec<三角形の通し番号>) -> Self {
        let 範囲 = 残り.iter().fold(三角形list[先頭.添字()].範囲(), |範囲, 番号| 範囲.囲む(三角形list[番号.添字()].範囲()));
        let mut 通し番号list = Vec::with_capacity(残り.len() + 1);
        通し番号list.push(先頭);
        通し番号list.extend(残り);
        if 通し番号list.len() <= 葉の三角形の数の上限 {
            return Self::三角形を持つ箱 { 範囲, 通し番号list };
        }
        let 軸 = 範囲.calc最長の軸();
        let 中央 = 通し番号list.len() / 2;
        通し番号list.select_nth_unstable_by(中央, |左, 右| 三角形list[左.添字()].範囲().calc軸の中央(軸).total_cmp(&三角形list[右.添字()].範囲().calc軸の中央(軸)));
        let 右の通し番号list = 通し番号list.split_off(中央);
        let mut 左の列 = 通し番号list.into_iter();
        let mut 右の列 = 右の通し番号list.into_iter();
        // 前提: 三角形の数が葉の上限を超えているので、中央は2以上で、左右の列はどちらも1つ以上の三角形を持つ。
        let (Some(左の先頭), Some(右の先頭)) = (左の列.next(), 右の列.next()) else {
            panic!("三角形の数が葉の上限を超えているので左右の列は空でない不変条件が破れている");
        };
        let 子list = [(左の先頭, 左の列.collect::<Vec<_>>()), (右の先頭, 右の列.collect::<Vec<_>>())].map(|(先頭, 残り)| Box::new(Self::from先頭と残り(三角形list, 先頭, 残り)));
        Self::分けた箱 { 範囲, 子list }
    }

    pub(super) fn 範囲(&self) -> 座標軸に沿った箱 {
        match self {
            Self::三角形を持つ箱 { 範囲, .. } | Self::分けた箱 { 範囲, .. } => *範囲,
        }
    }

    // 三角形の列は、木を作ったときの列である。
    pub(super) fn find最近点<'a, 値: 面の上で混ぜる値>(&self, 三角形list: &[値を持つ三角形<'a, 値>], 対象: 位置<ローカル>, 最近点: &mut Option<最近点の候補<'a, 値>>) {
        // 同じ距離で通し番号が小さい三角形を見落とさないため、下限が今の最近点の距離の2乗を超える場合だけその箱の探索を省く。
        if 最近点.as_ref().is_some_and(|最近点| self.範囲().calc距離の2乗の下限(対象) > 最近点.距離の2乗()) {
            return;
        }
        match self {
            Self::三角形を持つ箱 { 通し番号list, .. } => {
                for 番号 in 通し番号list {
                    let 候補 = 三角形list[番号.添字()].calc最近点(対象);
                    if 最近点.as_ref().is_none_or(|最近点| 候補.他より優先するか(最近点)) {
                        *最近点 = Some(候補);
                    }
                }
            }
            Self::分けた箱 { 子list, .. } => {
                let [左, 右] = 子list;
                let 探索順 = if 左.範囲().calc距離の2乗の下限(対象) <= 右.範囲().calc距離の2乗の下限(対象) {
                    [左, 右]
                } else {
                    [右, 左]
                };
                for 子 in 探索順 {
                    子.find最近点(三角形list, 対象, 最近点);
                }
            }
        }
    }
}
