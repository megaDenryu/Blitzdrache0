//! @explain @purpose @contract @coupled 等高線の当たり: 見下ろし図の図の点に最も近い等高線の頂点か辺を、半径(メートル)の内側から探す純粋な計算と、描いている途中の線を始点で閉じるかの判定。
//! 半径は呼び出し側が当たりの半径の画素を視点の倍率で割ってメートルへ直す。拡大しても当たりの大きさが画面の上で同じになるためである。
//! 同じ距離の候補は、後の等高線・後の頂点を選ぶ。ブラウザ版の `等高線の当たり判定.ts` と同じ規則である。

use blitz_chunk_editing_core::チャンク中心から測った水平の位置;
use blitz_chunk_editing_core::見下ろし図::{等高線, 等高線List, 等高線の形, 等高線の番号};
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::図の上の距離;
use sengen_egui::図の点;

use super::見下ろし図の座標def::to図の点;

/// @explain 等高線の当たりとは、当たった等高線の番号と、動かす頂点の番号(頂点なら1つ、辺なら両端の2つ)の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 等高線の当たり {
    頂点 {
        番号: 等高線の番号,
        /// @explain 当たった頂点の、頂点listの中の番号。
        頂点の番号: usize,
    },
    /// @explain 辺に当たった。閉じた線の戻りの辺を含む。
    辺 {
        番号: 等高線の番号,
        /// @explain 辺の両端の頂点の、頂点listの中の番号。
        両端: [usize; 2],
    },
}

impl M不変Data for 等高線の当たり {}
impl MValueObject for 等高線の当たり {}

impl 等高線の当たり {
    /// @explain 点から半径の内側で最も近い頂点を探し、無ければ最も近い辺を探す。どちらも無ければ None。
    pub fn find当たり(一覧: &等高線List, 点: 図の点, 半径: 図の上の距離) -> Option<Self> {
        Self::find頂点(一覧, 点, 半径).or_else(|| Self::find辺(一覧, 点, 半径))
    }

    pub fn 番号(&self) -> 等高線の番号 {
        match self {
            Self::頂点 { 番号, .. } | Self::辺 { 番号, .. } => *番号,
        }
    }

    fn find頂点(一覧: &等高線List, 点: 図の点, 半径: 図の上の距離) -> Option<Self> {
        let mut 最も近い = None;
        let mut 最も近い距離 = 半径;
        for (線の位置, 線) in 一覧.等高線list().iter().enumerate() {
            for (頂点の番号, 頂点) in 線.頂点list().iter().enumerate() {
                let 距離 = 図の上の距離::from二点(点, to図の点(*頂点));
                if 距離 <= 最も近い距離 {
                    最も近い距離 = 距離;
                    最も近い = Some(Self::頂点 {
                        番号: 等高線の番号::from一覧の中の位置(線の位置),
                        頂点の番号,
                    });
                }
            }
        }
        最も近い
    }

    fn find辺(一覧: &等高線List, 点: 図の点, 半径: 図の上の距離) -> Option<Self> {
        let mut 最も近い = None;
        let mut 最も近い距離 = 半径;
        for (線の位置, 線) in 一覧.等高線list().iter().enumerate() {
            let 頂点 = 線.頂点list();
            for 両端 in 辺の両端list(線) {
                let 距離 = 図の上の距離::from点と線分(点, to図の点(頂点[両端[0]]), to図の点(頂点[両端[1]]));
                if 距離 <= 最も近い距離 {
                    最も近い距離 = 距離;
                    最も近い = Some(Self::辺 {
                        番号: 等高線の番号::from一覧の中の位置(線の位置),
                        両端,
                    });
                }
            }
        }
        最も近い
    }
}

/// @contract 描いている途中の頂点が3つ以上あり、点が始点から半径の内側にあれば、線を閉じて確定する。
pub fn 始点で閉じるか(頂点list: &[チャンク中心から測った水平の位置], 点: 図の点, 半径: 図の上の距離) -> bool {
    頂点list.len() >= 3 && 頂点list.first().is_some_and(|始点| 図の上の距離::from二点(to図の点(*始点), 点) <= 半径)
}

// @explain 等高線の辺の両端の頂点の番号のlist。頂点が3つ以上の閉じた線は、最後から最初へ戻る辺を含む。
fn 辺の両端list(線: &等高線) -> Vec<[usize; 2]> {
    let 数 = 線.頂点list().len();
    let 戻りの辺 = (線.形() == 等高線の形::閉じた線 && 数 >= 3).then(|| [数 - 1, 0]);
    (1..数).map(|後| [後 - 1, 後]).chain(戻りの辺).collect()
}
