//! @explain @coupled 辺の両端の保存の形。両端の頂点を、由来の表の番号で持つ。書き出しと読み込みは、由来の表の書き手と読んだ由来の表が行う。

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(crate) struct 辺の両端素データ {
    小さい方の端: u32,
    大きい方の端: u32,
}

impl 辺の両端素データ {
    // @coupled @explain 両端の頂点の番号から作る。由来の表の書き手が使う。
    pub(super) fn from両端の番号(小さい方の端: u32, 大きい方の端: u32) -> Self {
        Self { 小さい方の端, 大きい方の端 }
    }

    // @coupled @explain 小さい方の端の頂点の番号。読んだ由来の表が使う。
    pub(super) fn 小さい方の端(&self) -> u32 {
        self.小さい方の端
    }

    // @coupled @explain 大きい方の端の頂点の番号。読んだ由来の表が使う。
    pub(super) fn 大きい方の端(&self) -> u32 {
        self.大きい方の端
    }
}
