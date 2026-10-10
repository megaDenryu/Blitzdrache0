//! 地形の焼き。高さ格子と地表材質の重み格子から、詳細段つきの地面の描画対象と地表の面の問い合わせを作る。
//! ファイルも安定IDもアセットコンパイラのコンパイル係も知らない。ファイルからの読み込みと格納・カタログ・同居植生・
//! 世界ごとの地面の色の選択は、このクレートを使うアセットコンパイラが持つ。
//! このクレートはblitz_engine・blitz_collision・blitz_math・thiserrorだけを知る。アセットコンパイラとエディターが
//! 同じ焼きの関数を呼び、ゲームとエディターで同じ地面の描画対象を得るためである。
//!
//! 高さ格子の値は`height_grid`が、地表材質の重み格子の値とそのテクスチャへの写しは`surface_weights`が、
//! 詳細段のメッシュ・地面の描画対象・地表の面・地面の材質は`terrain`が、失敗の型は`地形の焼きのエラーの定義`が持つ。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断15」

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod height_grid;
mod nonnegative_floor;
mod surface_weights;
mod terrain;
#[path = "地形の焼きのエラーの定義.rs"]
mod 地形の焼きのエラーの定義;

pub use height_grid::{高さ格子, try_高さ格子を切り出す, 高さ格子エラー, 高さ格子諸元};
pub use nonnegative_floor::負でない床をu16にする;
pub use surface_weights::{地表層の数, 地表材質の重み格子, 地表材質の重み格子エラー, 地表材質の重み格子諸元};
pub use terrain::{calc地形の単色材質, try_calc地表の層の重ね合わせの材質, try_段別メッシュを焼く, 草地のベースカラー係数, 頂点だけの焼き, try_calc高さ格子の地面の描画対象};
pub use 地形の焼きのエラーの定義::地形の焼きError;
