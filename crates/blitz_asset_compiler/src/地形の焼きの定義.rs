//! 地形の焼き。高さ格子と地表材質の重み格子から、詳細段つきの地面の描画対象と地表の面の問い合わせを作る。
//! ファイルも安定IDもアセットコンパイラのコンパイル係も知らない。ファイルからの読み込みと格納・カタログ・同居植生・
//! 世界ごとの地面の色の選択は、この部分木の外のアセットコンパイラが持つ。
//! この部分木はblitz_engine・blitz_collision・blitz_math・thiserrorだけを知る。エディターがゲームと同じ焼きの関数を
//! 呼べるよう、後でこの部分木を中身を変えずに地形の焼きのクレートへ移すためである。
//!
//! 高さ格子の値は`height_grid`が、地表材質の重み格子の値とそのテクスチャへの写しは`surface_weights`が、
//! 詳細段のメッシュ・地面の描画対象・地表の面・地面の材質は`terrain`が、失敗の型は`地形の焼きのエラーの定義`が持つ。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断15」

#[path = "地形の焼きの定義/height_grid.rs"]
mod height_grid;
#[path = "地形の焼きの定義/nonnegative_floor.rs"]
mod nonnegative_floor;
#[path = "地形の焼きの定義/surface_weights.rs"]
mod surface_weights;
#[path = "地形の焼きの定義/terrain.rs"]
mod terrain;
#[path = "地形の焼きの定義/地形の焼きのエラーの定義.rs"]
mod 地形の焼きのエラーの定義;

pub use height_grid::{高さ格子, 高さ格子を切り出す, 高さ格子エラー, 高さ格子諸元};
pub use nonnegative_floor::負でない床をu16にする;
pub use surface_weights::{地表層の数, 地表材質の重み格子, 地表材質の重み格子エラー, 地表材質の重み格子諸元};
pub use terrain::{単位変換を作る, 地形の単色材質を作る, 地表の層の重ね合わせの材質を作る, 段別メッシュを焼く, 高さ格子から地面の描画対象を作る};
pub use 地形の焼きのエラーの定義::地形の焼きのエラー;
