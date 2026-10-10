//! 高さ格子から地面の描画対象を焼く工程と、高さ格子の上の地表の面の問い合わせ。走査順・三角形の対角・法線の求め方をすべて固定しているため、
//! 同じ格子からは常に同じ描画対象を得る。詳細段は全段をここで焼き、地形LODメッシュ群として1つの描画対象へまとめる。
//!
//! 詳細段のメッシュは`lod_bake`(と子の工程の`lod_level`・`surface`・`skirt`・`skirt_depth`・`vertex`)が、
//! 地面の描画対象は`ground_object`が、地表材質の重みから地面の材質を作る工程は`ground_material`が、
//! 地表の面の問い合わせは`ground_height`が持つ。高さだけが変わったときに全詳細段の頂点だけを焼き直す工程は`頂点だけの焼きの定義`が持つ。
//! 参照: `_doc/設計/地形とカメラ相対描画.md`「地形の表現」

#[path = "terrain/ground_height.rs"]
mod ground_height;
#[path = "terrain/ground_material.rs"]
mod ground_material;
#[path = "terrain/ground_object.rs"]
mod ground_object;
#[path = "terrain/lod_bake.rs"]
mod lod_bake;
#[path = "terrain/lod_level.rs"]
mod lod_level;
#[path = "terrain/skirt.rs"]
mod skirt;
#[path = "terrain/skirt_depth.rs"]
mod skirt_depth;
#[path = "terrain/surface.rs"]
mod surface;
#[cfg(test)]
#[path = "terrain/terrain_tests.rs"]
mod terrain_tests;
#[path = "terrain/vertex.rs"]
mod vertex;
#[path = "terrain/頂点だけの焼きの定義.rs"]
mod 頂点だけの焼きの定義;

pub use ground_material::try_calc地表の層の重ね合わせの材質;
pub use ground_object::{calc地形の単色材質, try_calc高さ格子の地面の描画対象, 草地のベースカラー係数};
pub use lod_bake::try_段別メッシュを焼く;
pub use 頂点だけの焼きの定義::頂点だけの焼き;
