// @explain @contract 形ごとの共有の数の計算: ゲームオブジェクトの木を1回走査して、形ごとに、その形を指すゲームオブジェクトの数を数える工程。受け取るのは木であり、返すのは形ごとの共有の数Mapである。
// 1つのゲームオブジェクトが同じ形を複数のコンポーネントで指しても、1と数える。

use std::collections::{BTreeMap, BTreeSet};

use blitz_model_editing_core::形の識別子;

use super::{ゲームオブジェクトの木, 共有の数, 形ごとの共有の数Map};

impl ゲームオブジェクトの木 {
    /// @explain 形ごとの、その形を指すゲームオブジェクトの数の表。木を1回だけ走査する。
    pub fn calc形ごとの共有の数map(&self) -> 形ごとの共有の数Map {
        let mut 数map: BTreeMap<形の識別子, usize> = BTreeMap::new();
        for (_, ノード) in self.iterノード() {
            let 指す形set: BTreeSet<形の識別子> = ノード.ゲームオブジェクト().iter指す形().collect();
            for 形 in 指す形set {
                *数map.entry(形).or_default() += 1;
            }
        }
        形ごとの共有の数Map::from共有の数map(数map.into_iter().map(|(形, 数)| (形, 共有の数::from数(数))).collect())
    }
}
