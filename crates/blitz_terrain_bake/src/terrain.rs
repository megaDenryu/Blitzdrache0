//! 高さ格子から地面の描画対象を焼く工程と、高さ格子の上の地表の面の問い合わせ。走査順・三角形の対角・法線の求め方をすべて固定しているため、
//! 同じ格子からは常に同じ描画対象を得る。詳細段は全段をここで焼き、地形LODメッシュ群として1つの描画対象へまとめる。
//!
//! 詳細段のメッシュは`詳細段の焼き`(と子の工程の`地形段諸元def`・`surface`・`skirt`・`スカートの深さ`・`vertex`)が、
//! 地面の描画対象は`地面の描画対象`が、地表材質の重みから地面の材質を作る工程は`地面の材質`が、
//! 地表の面の問い合わせは`地表の高さ`が持つ。高さだけが変わったときに全詳細段の頂点だけを焼き直す工程は`頂点だけの焼きの定義`が持つ。
//! 参照: `_doc/設計/地形とカメラ相対描画.md`「地形の表現」

#[path = "terrain/skirt.rs"]
mod skirt;
#[path = "terrain/surface.rs"]
pub(crate) mod surface;
#[path = "terrain/vertex.rs"]
mod vertex;
#[path = "terrain/スカートの深さ.rs"]
mod スカートの深さ;
#[cfg(test)]
#[path = "terrain/地形tests.rs"]
pub(crate) mod 地形tests;
#[path = "terrain/地形段諸元def.rs"]
pub(crate) mod 地形段諸元def;
#[path = "terrain/地表の高さ.rs"]
mod 地表の高さ;
#[path = "terrain/地面の描画対象.rs"]
mod 地面の描画対象;
#[path = "terrain/地面の材質.rs"]
mod 地面の材質;
#[path = "terrain/詳細段の焼き.rs"]
mod 詳細段の焼き;
#[path = "terrain/頂点だけの焼きdef.rs"]
mod 頂点だけの焼きdef;

pub use 地面の描画対象::{calc地形の単色材質, try_calc高さ格子の地面の描画対象, 草地のベースカラー係数};
pub use 地面の材質::try_calc地表の層の重ね合わせの材質;
pub use 詳細段の焼き::try_段別メッシュを焼く;
pub use 頂点だけの焼きdef::頂点だけの焼き;
