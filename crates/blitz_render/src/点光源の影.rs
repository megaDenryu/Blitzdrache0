//! 点光源の影の数学。影を持てる灯の件数と層の割り当て、面ごとの投影、比較深度の作り方を持つ。
//! ここにあるのは純粋な計算だけであり、Vulkanの資源も描画の順序も知らない。
//! ashに触れないため、平坦な再エクスポートへ混ぜずモジュールごと公開し、型を`point_light_shadow::`で辿れるようにする。
//!
//! このモジュールが投影の契約の正本であり、`shaders/point_light_shadow_projection.slang`がその写しになる
//! (多段シャドウの距離区分のブレンドで`cascade/blend.rs`が正本、`shaders/cascade_shadow.slang`が写しであるのと同じ関係)。
//! CPU側に正本を置くのは、近面と遠面での値・主軸が同値になる境界での一致・面ごとの投影と立方体の写像の一致を
//! ユニットテストで検査できるようにするためである。
//! 参照: `_doc/設計/クラスタ多光源と点光源の影.md`「判断l」「判断m」

#[path = "点光源の影/capacity.rs"]
mod capacity;
#[path = "点光源の影/深度の偏り.rs"]
mod 深度の偏り;
#[path = "点光源の影/面の直交基底def.rs"]
mod 面の直交基底def;
#[path = "点光源の影/face_frustum.rs"]
mod face_frustum;
#[path = "点光源の影/点光源の影の入力の生成error.rs"]
mod 点光源の影の入力の生成error;
#[path = "点光源の影/主軸の距離.rs"]
mod 主軸の距離;
#[path = "点光源の影/投影の契約def.rs"]
mod 投影の契約def;
#[path = "点光源の影/影資源添字def.rs"]
mod 影資源添字def;

#[cfg(test)]
#[path = "点光源の影/比較深度tests.rs"]
mod 比較深度tests;
#[cfg(test)]
#[path = "点光源の影/face_frustum_tests.rs"]
mod face_frustum_tests;
#[cfg(test)]
#[path = "点光源の影/投影の契約tests.rs"]
mod 投影の契約tests;
#[cfg(test)]
#[path = "点光源の影/影資源添字tests.rs"]
mod 影資源添字tests;
#[cfg(test)]
#[path = "点光源の影/投影の契約test準備.rs"]
mod 投影の契約test準備;

pub use capacity::{影を持てる灯の上限件数, 点光源の影の層の総数, 点光源の影の面の一辺};
pub use 深度の偏り::点光源の影の深度の偏りのメートル;
pub use 面の直交基底def::{calc面の直交基底, 面の直交基底};
pub use face_frustum::面の錐台;
pub use 点光源の影の入力の生成error::点光源の影の入力の生成Error;
pub use 主軸の距離::calc光から表面へのベクトルの主軸の距離;
pub use 投影の契約def::投影の契約;
pub use 影資源添字def::{calc層番号から影資源添字と面, 影資源添字};
