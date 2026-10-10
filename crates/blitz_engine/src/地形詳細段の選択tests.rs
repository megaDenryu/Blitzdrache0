//! 地形LOD選択の検査。距離の境界値・ヒステリシス帯の内側での往復・緩和を通した隣接差・非常駐隣接の無視を確かめる。
//! 参照: `_doc/設計/地形とカメラ相対描画.md`「LOD」

#![allow(clippy::unwrap_used)]

#[path = "地形詳細段の選択tests/distance.rs"]
mod distance;
#[path = "地形詳細段の選択tests/selection.rs"]
mod selection;
#[path = "地形詳細段の選択tests/test準備.rs"]
mod test準備;
