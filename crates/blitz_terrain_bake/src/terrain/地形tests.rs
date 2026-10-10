//! 地形メッシュの構造検査。決定性・段構成・隣接チャンクの境界整合・段をまたぐ辺の部分集合・スカートの構造の5つを、焼いた地面の描画対象から組んだシーンそのもので確かめる。
//! 同居植生の個体を置く高さの取り出しも同じ高さ格子に載るため、`ground_height`が同じ材料で確かめる。
//! 参照: `_doc/設計/地形とカメラ相対描画.md`「DoDの検査設計」

#![allow(clippy::unwrap_used)]

#[path = "地形tests/boundary.rs"]
mod boundary;
#[path = "地形tests/test準備.rs"]
mod test準備;
#[path = "地形tests/地表の高さ.rs"]
mod 地表の高さ;
#[path = "地形tests/地表の高さと面.rs"]
mod 地表の高さと面;
#[path = "地形tests/skirt.rs"]
mod skirt;
#[path = "地形tests/structure.rs"]
mod structure;
#[path = "地形tests/頂点だけの焼きtests.rs"]
mod 頂点だけの焼きtests;
