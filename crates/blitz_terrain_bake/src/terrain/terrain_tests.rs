//! 地形メッシュの構造検査。決定性・段構成・隣接チャンクの境界整合・段をまたぐ辺の部分集合・スカートの構造の5つを、焼いた地面の描画対象から組んだシーンそのもので確かめる。
//! 同居植生の個体を置く高さの取り出しも同じ高さ格子に載るため、`ground_height`が同じ材料で確かめる。
//! 参照: `_doc/設計/地形とカメラ相対描画.md`「DoDの検査設計」

#![allow(clippy::unwrap_used)]

#[path = "terrain_tests/boundary.rs"]
mod boundary;
#[path = "terrain_tests/fixture.rs"]
mod fixture;
#[path = "terrain_tests/ground_height.rs"]
mod ground_height;
#[path = "terrain_tests/ground_height_surface.rs"]
mod ground_height_surface;
#[path = "terrain_tests/skirt.rs"]
mod skirt;
#[path = "terrain_tests/structure.rs"]
mod structure;
#[path = "terrain_tests/頂点だけの焼きの試験.rs"]
mod 頂点だけの焼きの試験;
