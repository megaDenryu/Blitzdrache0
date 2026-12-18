//! @explain @contract 割合を付けた番号List: 要素の番号を2つ以上、混ぜる割合とともに並べた列。引き継ぎの `割合で混ぜる` が使い、割合の和が 1 になることを型が守る。

use blitz_design::{MValueObject, M不変Data};

use super::割合を付けた番号listの生成error::割合を付けた番号Listの生成Error;
use super::混ぜる割合def::混ぜる割合;

/// @explain @contract @purpose 割合を付けた番号Listとは、要素の番号を2つ以上、混ぜる割合とともに並べた列のことである。割合は、作るときに渡した重みを重みの和で割った値であり、全部の割合の和は 1 である。
/// 混ぜる元が2つに満たない引き継ぎと、割合の和が 1 でない引き継ぎを、型の上で作れないようにするために置く。鏡で切った辺の切り口の頂点のように、元の要素を割合で混ぜる出力の要素が使う。
/// 先頭の1つと、空でない残りの列で持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 割合を付けた番号List<番号> {
    先頭: (番号, 混ぜる割合),
    残り: Vec<(番号, 混ぜる割合)>, // 1つ以上ある
}

impl<番号: Clone> M不変Data for 割合を付けた番号List<番号> {}
impl<番号: Clone + PartialEq> MValueObject for 割合を付けた番号List<番号> {}

impl<番号: Copy> 割合を付けた番号List<番号> {
    /// @explain @contract 番号と重みの組から、割合を付けた番号Listを作る。割合は、重みを重みの和で割った値にする。組が2つに満たないか、重みが 0 以下か有限でなければ拒む。
    pub fn try_from番号と重みの組list(組list: Vec<(番号, f32)>) -> Result<Self, 割合を付けた番号Listの生成Error> {
        if let Some((_, 重み)) = 組list.iter().find(|(_, 重み)| !重み.is_finite() || *重み <= 0.0) {
            return Err(割合を付けた番号Listの生成Error::重みが正の有限の数でない { 重み: *重み });
        }
        let 個数 = 組list.len();
        let 重みの和: f64 = 組list.iter().map(|(_, 重み)| f64::from(*重み)).sum();
        let mut 割合の組list = 組list.into_iter().map(|(番号, 重み)| (番号, 混ぜる割合::from確認済みの値(f64::from(重み) / 重みの和)));
        match (割合の組list.next(), 割合の組list.next()) {
            (Some(先頭), Some(次の要素)) => Ok(Self {
                先頭,
                残り: std::iter::once(次の要素).chain(割合の組list).collect(),
            }),
            _ => Err(割合を付けた番号Listの生成Error::組が2つに満たない { 個数 }),
        }
    }

    pub fn 先頭の番号(&self) -> 番号 {
        self.先頭.0
    }

    pub fn iter番号と割合(&self) -> impl Iterator<Item = (番号, 混ぜる割合)> + Clone {
        std::iter::once(self.先頭).chain(self.残り.iter().copied())
    }

    pub fn iter番号(&self) -> impl Iterator<Item = 番号> + Clone {
        self.iter番号と割合().map(|(番号, _)| 番号)
    }

    // @explain @purpose 全部の番号を置き換えた割合を付けた番号List。割合は変えない。置き換えが1つでも無しを返すなら、無しを返す。面の角の引き継ぎを、頂点の引き継ぎと同じ割合で作るために使う。
    pub(super) fn find番号を置き換えた<新しい番号: Copy>(&self, 置き換え: impl Fn(番号) -> Option<新しい番号>) -> Option<割合を付けた番号List<新しい番号>> {
        let 置き換えた組 = |(番号, 割合): (番号, 混ぜる割合)| 置き換え(番号).map(|新しい番号| (新しい番号, 割合));
        let 先頭 = 置き換えた組(self.先頭)?;
        let 残り: Option<Vec<(新しい番号, 混ぜる割合)>> = self.残り.iter().copied().map(置き換えた組).collect();
        Some(割合を付けた番号List { 先頭, 残り: 残り? })
    }
}
