//! 多段シャドウ(CSM)の数学。カメラ視錐台を距離区分へ分け、距離区分ごとに光空間の正射影を組み立てる。
//! ここにあるのは純粋な計算だけであり、Vulkanの資源も描画の順序も知らない。
//! ashに触れないため、平坦な再エクスポートへ混ぜずモジュールごと公開し、型を`cascade::`で辿れるようにする。
//! 参照: `_doc/設計/空と時間帯と遠距離シャドウ.md`「多段シャドウ(CSM)」

mod band;
mod blend;
mod bounding;
mod build;
mod camera_frustum;
mod diagnostic;
mod ortho;
mod ratio;
mod resolution;
mod settings;
pub(crate) mod snap;
pub(crate) mod split;
#[path = "cascade/多段def.rs"]
mod 多段def;
#[path = "cascade/奥行きの範囲def.rs"]
pub(crate) mod 奥行きの範囲def;
#[path = "cascade/平行投影の奥行きの帯def.rs"]
mod 平行投影の奥行きの帯def;
#[path = "cascade/平行投影の視野の直方体def.rs"]
mod 平行投影の視野の直方体def;
#[path = "cascade/平行投影への対応def.rs"]
mod 平行投影への対応def;
#[path = "cascade/影の解像度密度def.rs"]
mod 影の解像度密度def;
#[path = "cascade/明示の距離区分境界def.rs"]
mod 明示の距離区分境界def;
#[path = "cascade/距離区分の分け方def.rs"]
mod 距離区分の分け方def;
#[path = "cascade/距離区分の割り当てdef.rs"]
mod 距離区分の割り当てdef;
#[path = "cascade/距離区分へ分ける視野def.rs"]
mod 距離区分へ分ける視野def;
#[path = "cascade/距離区分マスクdef.rs"]
mod 距離区分マスクdef;
#[path = "cascade/透視投影の視錐台の分け方.rs"]
mod 透視投影の視錐台の分け方;

#[cfg(test)]
#[path = "cascade/多段tests.rs"]
mod 多段tests;

/// 距離区分の数。設計正本が目標値として定めた4で確定している。
pub const 距離区分数: usize = 4;
/// 距離区分の境界の数。分割深度とブレンド幅はこの数だけある。
pub const 距離区分の境界数: usize = 距離区分数 - 1;

pub use band::{距離区分の区間, 距離区分番号};
pub use blend::{距離区分のブレンド, 距離区分を選ぶ};
pub use diagnostic::{受光距離帯の幅メートル, 受光距離帯数, 画素診断};
pub use ratio::{実用分割混合率, 距離区分の重なり率};
pub use resolution::影の一辺解像度;
pub use settings::多段設定;
pub use 多段def::多段;
pub use 平行投影への対応def::影の多段の計算;
pub use 影の解像度密度def::影の解像度密度;
pub use 明示の距離区分境界def::明示の距離区分境界;
pub use 距離区分の分け方def::距離区分の分け方;
pub use 距離区分の割り当てdef::距離区分の割り当て;
pub use 距離区分マスクdef::距離区分マスク;
