//! @explain パネルごとの植物の絵の控えMap。植物を置くパネルごとに、植物の状態を1つずつ持つ。

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use blitz_art_nouveau_ornament_egui::装飾の図形::{画素の倍率, 装飾の図形};

use super::パネルの植物の状態def::パネルの植物の状態;
use super::描画1回の状態def::描画1回の状態;
use super::植物を置ける空きdef::植物を置ける空き;
use crate::パネルの番号;

/// @explain @contract パネルごとの植物の絵の控えMapとは、植物を置くパネルの番号から、そのパネルの植物の状態への対応のことである。
/// 状態は、パネルを最初に描くときに作り、描画をまたいで持つ。植物を置かないパネルは入れない。
#[derive(Debug, Default)]
pub(super) struct パネルごとの植物の絵の控えMap {
    パネルの状態map: HashMap<パネルの番号, パネルの植物の状態>,
}

impl パネルごとの植物の絵の控えMap {
    /// @explain パネルの中身の下の空きに描く植物の図形。植物を置かないパネル・空きが小さすぎるパネル・描かないパネルでは None を返す。
    pub(super) fn calc図形(&mut self, パネル: &パネルの番号, 空き: &植物を置ける空き, 倍率: 画素の倍率, 状態: &描画1回の状態) -> Option<装飾の図形> {
        let パネルの状態 = match self.パネルの状態map.entry(*パネル) {
            Entry::Occupied(既にある) => 既にある.into_mut(),
            Entry::Vacant(空き) => 空き.insert(パネルの植物の状態::fromパネル(パネル)?),
        };
        パネルの状態.calc図形(空き, 倍率, 状態)
    }
}
