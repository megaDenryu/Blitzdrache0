//! 地表材質の重み格子: チャンク1つ分の地表を4層(草・泥・岩・砂)でどう塗り分けたかを持つ値と、
//! その重みを地形のUVで標本できるテクスチャへ写す工程。標本は高さ格子の格子点と1対1で並び、1標本あたり4層ぶんのu8を持つ。
//! ここが持つのは値とテクスチャへの写しだけであり、ファイルのバイト列への格納と復元はアセットコンパイラの`surface_material::weights`が持つ。
//! 参照: `_doc/設計/マルチマテリアルと材質境界.md`

#[path = "surface_weights/weight_texture.rs"]
mod weight_texture;
#[cfg(test)]
#[path = "surface_weights/weight_texture_tests.rs"]
mod weight_texture_tests;
#[path = "surface_weights/地表材質の重み格子の定義.rs"]
mod 地表材質の重み格子の定義;
#[path = "surface_weights/地表材質の重み格子エラーの定義.rs"]
mod 地表材質の重み格子エラーの定義;
#[path = "surface_weights/地表材質の重み格子諸元の定義.rs"]
mod 地表材質の重み格子諸元の定義;

pub use weight_texture::重み格子をテクスチャへ写す;
pub use 地表材質の重み格子の定義::地表材質の重み格子;
pub use 地表材質の重み格子エラーの定義::地表材質の重み格子エラー;
pub use 地表材質の重み格子諸元の定義::地表材質の重み格子諸元;

/// 塗り分けの層の数の正本はエンジンの`地表層の数`である。重みの成分の並びと層のタイルの並びが同じ数でなければ、
/// 重みのどの成分がどのタイルに掛かるかがずれるため、写しを持たずに正本を見せ直す。
pub use blitz_engine::surface_layer_textures::地表層の数;
