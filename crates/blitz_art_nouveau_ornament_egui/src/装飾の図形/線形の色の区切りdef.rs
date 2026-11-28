//! 線形の色の区切り。

use blitz_art_nouveau_ornament::幾何::{ずれ, 点};
use blitz_art_nouveau_ornament::描く操作の列::変換の行列;
use blitz_art_nouveau_ornament::色::線形の色の傾き;
use blitz_design::{MValueObject, M不変Data};

use super::{calc収める前の線形の位置, 四角形, 図形の頂点};

// 線形の色の区切りとは、線形の色の傾きの色が egui の点の座標の上で一次式になる帯の境目と、点から色の傾きの上の位置を求める一次式のことである。
// 色の傾きの上の位置は点の一次式であり、色は位置0より前と1より後で端の色に張り付き、色の止まりの間で位置の一次式になる。
// 境目(位置0と1と色の止まりの位置の直線)で多角形を切ると、切った多角形の中で色が点の一次式になるので、egui が頂点の色を混ぜた色が Canvas の色と一致する(判断8の細分を、線形の色の傾きでは使わない)。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 線形の色の区切り {
    原点の位置: f64,     // egui の点の座標の原点の、色の傾きの上の位置(0〜1に収める前)
    位置の傾き: ずれ,    // 点が x の向きと y の向きへ1動いたときの、位置の変わり
    境目list: Vec<f64>, // 位置の昇順に並んだ、重ならない境目の位置
}

impl M不変Data for 線形の色の区切り {}
impl MValueObject for 線形の色の区切り {}

impl 線形の色の区切り {
    // 線形の色の傾きと、egui の点の座標を塗りの局所の座標へ戻す行列から作る。
    // 同じ位置の色の止まり(色が飛ぶ所)があれば、境目の上の頂点がどちらの色を取るかで手前の帯の色が変わってしまうので、区切れないとして None を返す。
    pub(super) fn from色の傾き(色の傾き: &線形の色の傾き, 画面から局所へ: &変換の行列) -> Option<Self> {
        let 止まりlist = 色の傾き.色の止まりlist().止まりlist();
        if 止まりlist.windows(2).any(|隣り合う止まり| 隣り合う止まり[0].位置() == 隣り合う止まり[1].位置()) {
            return None;
        }
        let 位置を求める = |点: 点| calc収める前の線形の位置(色の傾き, 画面から局所へ.calc写した点(点));
        let 原点の位置 = 位置を求める(点::from座標(0.0, 0.0));
        let 位置の傾き = ずれ::from成分(位置を求める(点::from座標(1.0, 0.0)) - 原点の位置, 位置を求める(点::from座標(0.0, 1.0)) - 原点の位置);
        let mut 境目list: Vec<f64> = Vec::with_capacity(止まりlist.len() + 2);
        境目list.push(0.0);
        境目list.extend(止まりlist.iter().map(|止まり| 止まり.位置()));
        境目list.push(1.0);
        境目list.dedup();
        Some(Self {
            原点の位置,
            位置の傾き,
            境目list,
        })
    }

    // 四角形の並びを、それぞれ中を通る境目の直線で切った、凸の多角形の並び。
    pub(super) fn calc切った多角形list(&self, 四角形list: &[四角形]) -> Vec<Vec<図形の頂点>> {
        let mut 切った列 = Vec::with_capacity(四角形list.len());
        for 四角形 in 四角形list {
            self.多角形を切って足す(四角形, &mut 切った列);
        }
        切った列
    }

    // 凸の多角形(頂点を回る順に並べたもの)を、多角形の中を通る境目の直線で切り、切った凸の多角形を位置の小さい側から順に、切った列へ足す。中を通る境目が無ければ、多角形をそのまま足す。
    fn 多角形を切って足す(&self, 多角形: &[図形の頂点], 切った列: &mut Vec<Vec<図形の頂点>>) {
        let (最小, 最大) = 多角形.iter().map(|頂点| self.calc位置(頂点)).fold((f64::INFINITY, f64::NEG_INFINITY), |(最小, 最大), 位置| (最小.min(位置), 最大.max(位置)));
        let mut 残り = 多角形.to_vec();
        for 境目 in self.境目list.iter().copied().filter(|境目| 最小 < *境目 && *境目 < 最大) {
            let (手前, 向こう) = self.calc境目で分けた多角形(&残り, 境目);
            切った列.push(手前);
            残り = 向こう;
        }
        切った列.push(残り);
    }

    // 頂点の、色の傾きの上の位置(0〜1に収める前)。
    fn calc位置(&self, 頂点: &図形の頂点) -> f64 {
        let 点 = 頂点.点();
        self.原点の位置 + self.位置の傾き.x() * 点.x() + self.位置の傾き.y() * 点.y()
    }

    // 凸の多角形を、位置が境目以下の側と以上の側の2つの凸の多角形に分ける(Sutherland–Hodgman の方法を両側へ同時に当てる)。境目の上で新しく作る頂点は、点とぼかしの濃さを辺の上で混ぜ、両側に入れる。
    fn calc境目で分けた多角形(&self, 多角形: &[図形の頂点], 境目: f64) -> (Vec<図形の頂点>, Vec<図形の頂点>) {
        let (mut 手前, mut 向こう) = (Vec::with_capacity(多角形.len() + 1), Vec::with_capacity(多角形.len() + 1));
        for (番号, 今) in 多角形.iter().enumerate() {
            let 前 = &多角形[(番号 + 多角形.len() - 1) % 多角形.len()];
            let (前の差, 今の差) = (self.calc位置(前) - 境目, self.calc位置(今) - 境目);
            if (前の差 < 0.0 && 今の差 > 0.0) || (前の差 > 0.0 && 今の差 < 0.0) {
                let 境目の頂点 = 前.calc間の頂点(今, 前の差 / (前の差 - 今の差));
                手前.push(境目の頂点);
                向こう.push(境目の頂点);
            }
            if 今の差 <= 0.0 {
                手前.push(*今);
            }
            if 今の差 >= 0.0 {
                向こう.push(*今);
            }
        }
        (手前, 向こう)
    }
}
