//! @explain 凸の多角形。

use blitz_art_nouveau_ornament::幾何::点;
use blitz_art_nouveau_ornament::描く操作の列::{凸の切り抜き, 変換の行列};
use blitz_design::{MValueObject, M不変Data};

use super::{図形の頂点, 平らにした部分経路, 画素の倍率};

// @explain @external 凸の多角形とは、凸の切り抜きを egui の点の座標の折れ線にした、三角形を切る形のことである。三角形をこの内側だけに切る(Sutherland–Hodgman の方法。判断8)。
// 向きの符号は、頂点の列の回る向き(面積の符号)である。面積の無い形は何も残さない(Canvas でも何も描かれない)。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 凸の多角形 {
    点list: Vec<点>,
    向きの符号: f64,
}

impl M不変Data for 凸の多角形 {}
impl MValueObject for 凸の多角形 {}

impl 凸の多角形 {
    // @explain 凸の切り抜きの部分経路を外の行列で写し、折れ線に分けて作る。アフィン変換で写しても凸のままである。
    pub(super) fn from凸の切り抜き(切り抜き: &凸の切り抜き, 外の行列: &変換の行列, 画素の倍率: &画素の倍率) -> Self {
        let 点list = 平らにした部分経路::from部分経路(切り抜き.部分経路(), 外の行列, 画素の倍率).into点list();
        let 面積の2倍: f64 = match 点list.split_first() {
            Some((最初, 残り)) => 残り.windows(2).map(|隣り合う点| (隣り合う点[0] - *最初).calc外積(隣り合う点[1] - *最初)).sum(),
            None => 0.0,
        };
        let 向きの符号 = if 面積の2倍 == 0.0 { 0.0 } else { 面積の2倍.signum() };
        Self { 点list, 向きの符号 }
    }

    // @explain 凸の多角形(頂点を回る順に並べたもの)のうち、この形の内側にある部分。境目で新しく作る頂点は、点とぼかしの濃さを辺の上で混ぜる。
    pub(super) fn calc切った多角形(&self, 多角形: &[図形の頂点]) -> Vec<図形の頂点> {
        if self.向きの符号 == 0.0 {
            return Vec::new();
        }
        let mut 残り = 多角形.to_vec();
        for (番号, 始め) in self.点list.iter().enumerate() {
            let 終わり = self.点list[(番号 + 1) % self.点list.len()];
            残り = self.calc辺の内側の多角形(&残り, *始め, 終わり);
            if 残り.is_empty() {
                break;
            }
        }
        残り
    }

    // @explain 多角形のうち、この形の1つの辺(始めから終わりへ)の内側の部分。
    fn calc辺の内側の多角形(&self, 多角形: &[図形の頂点], 始め: 点, 終わり: 点) -> Vec<図形の頂点> {
        let 内側への距離 = |頂点: &図形の頂点| self.向きの符号 * (終わり - 始め).calc外積(頂点.点() - 始め);
        let mut 残り = Vec::with_capacity(多角形.len() + 1);
        for (番号, 今) in 多角形.iter().enumerate() {
            let 前 = &多角形[(番号 + 多角形.len() - 1) % 多角形.len()];
            let (前の距離, 今の距離) = (内側への距離(前), 内側への距離(今));
            if (前の距離 >= 0.0) != (今の距離 >= 0.0) {
                残り.push(前.calc間の頂点(今, 前の距離 / (前の距離 - 今の距離)));
            }
            if 今の距離 >= 0.0 {
                残り.push(*今);
            }
        }
        残り
    }
}
