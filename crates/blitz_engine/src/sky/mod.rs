//! 空と太陽の設定: 世界時刻から天空状態(太陽方向・方向光の色と強度・環境光・露出補正段・影の有効性)を
//! 返す純関数と、時刻だけでは決まらない値を持つシーンの空と太陽の設定。同一の世界時刻からは常に同一の天空状態が得られる。
//! 描画への配線は空パスと時間帯統合の段が行い、この層は絵を知らない。
//! 参照: `_doc/設計/空と時間帯と遠距離シャドウ.md`「時刻の型」

mod aerial_key;
mod ambient;
/// 大気媒体の語彙は数が多く、空と太陽の平坦な再エクスポートへ混ぜると呼び出し側が出どころを追えなくなるため、モジュールごと公開する。
pub mod atmosphere;
mod daylight_factor;
mod default_constant;
mod derive;
mod distant_environment_key;
mod exposure_stop;
mod radiance_color;
mod representative_zenith_cosine;
mod shadow_validity;
mod sky_error;
mod sky_state;
mod skyview_key;
mod sun_direction;
mod sun_light_color;
mod sun_light_intensity;
mod sun_position;
mod sun_zenith_crossing;
mod sun_zenith_crossing_direction;
mod sun_zenith_crossing_search;
mod sun_zenith_interval;
mod thinning_step;
#[path = "世界の空の宣言の定義.rs"]
mod 世界の空の宣言の定義;
#[path = "世界の間接照明の方式の定義.rs"]
mod 世界の間接照明の方式の定義;
#[path = "天球の幾何条件の定義.rs"]
mod 天球の幾何条件の定義;
#[path = "太陽光の導出係数の定義.rs"]
mod 太陽光の導出係数の定義;
#[path = "昼夜の移り方の係数の定義.rs"]
mod 昼夜の移り方の係数の定義;
#[path = "空と太陽の設定の定義.rs"]
mod 空と太陽の設定の定義;
#[path = "空の描画設定の定義.rs"]
mod 空の描画設定の定義;

#[cfg(test)]
mod aerial_key_tests;
#[cfg(test)]
mod continuity_tests;
#[cfg(test)]
mod derive_tests;
#[cfg(test)]
mod sun_symmetry_tests;
#[cfg(test)]
mod sun_zenith_crossing_tests;
#[cfg(test)]
mod sun_zenith_interval_tests;
#[cfg(test)]
#[path = "空と太陽の設定の値域の試験.rs"]
mod 空と太陽の設定の値域の試験;

pub use aerial_key::空中遠近キー;
pub use ambient::環境光強度;
pub use daylight_factor::昼係数;
pub use derive::try_calc天空状態;
pub use distant_environment_key::遠方環境キー;
pub use exposure_stop::露出補正段;
pub use radiance_color::放射輝度色;
pub use representative_zenith_cosine::代表天頂余弦;
pub use shadow_validity::影の有効性;
pub use sky_error::天空状態の計算Error;
pub use sky_state::天空状態;
pub use skyview_key::スカイビューキー;
pub use sun_direction::太陽方向;
pub use sun_light_color::太陽光色;
pub use sun_light_intensity::太陽光強度;
pub use sun_zenith_crossing::{try_一日の区間の跨ぎを列挙する, 太陽天頂区間の跨ぎ};
pub use sun_zenith_crossing_direction::跨ぎの方向;
pub use sun_zenith_interval::太陽天頂区間;
pub use thinning_step::間引きの刻みの設定;
pub use 世界の空の宣言の定義::世界の空の宣言;
pub use 世界の間接照明の方式の定義::世界の間接照明の方式;
pub use 天球の幾何条件の定義::天球の幾何条件;
pub use 太陽光の導出係数の定義::太陽光の導出係数;
pub use 昼夜の移り方の係数の定義::昼夜の移り方の係数;
pub use 空と太陽の設定の定義::空と太陽の設定;
pub use 空の描画設定の定義::空の描画設定;
