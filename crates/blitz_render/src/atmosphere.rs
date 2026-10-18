//! 大気の数学。高度から密度、視線と球の交差、経路に沿った光学距離、透過率、散乱の角度分布を求める。
//! ここにあるのは純粋な計算だけであり、Vulkanの資源も描画の順序も知らない。
//! ashに触れないため、平坦な再エクスポートへ混ぜずモジュールごと公開し、型を`atmosphere::`で辿れるようにする。
//!
//! このモジュールがプリコンピュートのベイク済み画像の正本であり、コンピュートシェーダーはこの式の写しになる
//! (多段シャドウの距離区分のブレンドで`cascade/blend.rs`が正本、`shaders/cascade_shadow.slang`が写しであるのと同じ関係)。
//! CPU側に正本を置くのは、閉形式との一致・正規化・単調性といった性質をユニットテストで検査できるようにするためである。
//!
//! 内側は関心事ごとに8つの子モジュールへ分かれる。量(`quantity`)・媒体(`medium`)・幾何(`geometry`)・
//! 写像(`mapping`)・表(`table`)・積分(`integration`)・供給(`supply`)・焼き上げ(`bake`)であり、依存はこの並びの向きにだけ流れる。
//! この階層を採るのは、ベイク済み画像が1枚増えるたびに写像・積分・焼き上げの3つがそろって増え、平坦な並びでは
//! どの3つが1組なのかも、どの関心事に属するのかも読めなくなるためである。外から見える名前はこのファイルの
//! 再エクスポートが決めるため、階層の変更が呼び出し側へ漏れない。
//!
//! 計算はf64で行い、f32へ狭めるのは呼び出し側へ返す境界だけである。理由は`narrowing.rs`にある。
//! 参照: `_doc/設計/空と時間帯と遠距離シャドウ.md`「大気のベイク済み画像方式の設計(第7段で実装する)」

mod bake;
mod error;
mod geometry;
pub(crate) mod integration;
mod mapping;
mod medium;
pub(crate) mod narrowing;
pub(crate) mod quantity;
mod supply;
mod table;

#[cfg(test)]
#[path = "atmosphere/大気tests.rs"]
mod 大気tests;

pub use bake::skyview_condition::スカイビュー観測条件;
pub use bake::skyview_lut::{try_スカイビューのベイク済み画像のテクセル値, try_スカイビューのベイク済み画像を焼く};
pub use bake::多重散乱のベイク済み画像を焼く::{try_多重散乱のベイク済み画像のテクセル値, try_多重散乱のベイク済み画像を焼く};
pub use bake::空中遠近ボリュームを焼く::{try_空中遠近ボリュームのボクセル値, try_空中遠近ボリュームを焼く, 空中遠近ボリュームの材料};
pub use bake::空中遠近観測条件::空中遠近観測条件;
pub use bake::透過率のベイク済み画像を焼く::{try_透過率のベイク済み画像のテクセル値, try_透過率のベイク済み画像を焼く};
pub use bake::遠方環境を焼く::{try_遠方環境のテクセル値, try_遠方環境を焼く};
pub use error::大気数学Error;
pub use geometry::frustum_rays::視錐台の向き;
pub use geometry::intersect::{地平線の天頂余弦, 大気上端までの距離, 惑星までの距離, 視線が惑星と交差するか};
pub use integration::phase::{ミー位相関数, レイリー位相関数};
pub use integration::transmittance::上端までの透過率;
pub use integration::光学距離::上端までの光学距離;
pub use integration::太陽の見え方;
pub use mapping::skyview_lookup::try_calcワールドの視線からスカイビューのベイク済み画像の視線;
pub use mapping::skyview_mapping::{calcスカイビューのベイク済み画像の単位位置, try_calcスカイビューのベイク済み画像の視線, スカイビューのベイク済み画像の視線};
pub use mapping::テクセルの単位位置::{単位位置からテクセル中心のuv, 端から端への単位位置};
pub use mapping::多重散乱のベイク済み画像の写像::{calc多重散乱のベイク済み画像の単位位置, try_calc多重散乱のベイク済み画像の条件, 多重散乱のベイク済み画像の条件};
pub use mapping::大気のベイク済み画像の解像度::大気のベイク済み画像の解像度;
pub use mapping::太陽相対フレーム::{太陽相対フレーム, 太陽相対座標の太陽方向};
pub use mapping::空中遠近ボリュームの写像::{
    calc空中遠近ボリュームの奥行き位置, calc空中遠近ボリュームの標本座標, calc空中遠近ボリュームの画面位置, calc空中遠近ボリュームの距離, 空中遠近ボリュームの奥行き添字の位置
};
pub use mapping::透過率のベイク済み画像の写像::{calc透過率のベイク済み画像のuv, try_calc透過率のベイク済み画像の視線, テクセル中心のuv, 透過率のベイク済み画像の視線};
pub use mapping::遠方環境の解像度::{立方体の面数, 遠方環境の解像度};
pub use medium::density::calc規格化密度;
pub use medium::大気内観測点::大気内観測点;
pub use medium::大気散乱媒体::大気散乱媒体;
pub use medium::密度分布::密度分布;
pub use medium::密度分布層::密度分布層;
pub use medium::消散媒体::消散媒体;
pub use quantity::asymmetry::位相非対称係数;
pub use quantity::skyview_rgb::スカイビュー放射輝度RGB;
pub use quantity::位相関数値::位相関数値;
pub use quantity::単位方向::単位方向;
pub use quantity::地表反射率rgb::地表反射率RGB;
pub use quantity::多重散乱rgb::多重散乱RGB;
pub use quantity::天空放射輝度rgb::天空放射輝度RGB;
pub use quantity::天頂余弦::天頂余弦;
pub use quantity::散乱角余弦::散乱角余弦;
pub use quantity::方位余弦::方位余弦;
pub use quantity::消散係数rgb::消散係数RGB;
pub use quantity::減衰成分::減衰成分;
pub use quantity::積分標本数::積分標本数;
pub use quantity::空中遠近ボクセル値::空中遠近ボクセル値;
pub use quantity::規格化密度::規格化密度;
pub use quantity::透過率rgb::透過率RGB;
pub use supply::radiance_scale::天空放射輝度の尺度;
pub use supply::天空放射輝度供給::天空放射輝度供給;
pub use table::skyview_table::スカイビュー表;
pub use table::多重散乱表::多重散乱表;
pub use table::透過率表::透過率表;
