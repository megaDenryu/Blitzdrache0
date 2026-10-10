//! 空と太陽の設定: 世界時刻から天空状態(太陽方向・方向光の色と強度・環境光・露出補正段・影の有効性)を
//! 返す純関数と、時刻だけでは決まらない値を持つシーンの空と太陽の設定。同一の世界時刻からは常に同一の天空状態が得られる。
//! 描画への配線は空パスと時間帯統合の段が行い、この層は絵を知らない。
//! 参照: `_doc/設計/空と時間帯と遠距離シャドウ.md`「時刻の型」

#[path = "sky/ambient.rs"]
mod ambient;
/// 大気媒体の語彙は数が多く、空と太陽の平坦な再エクスポートへ混ぜると呼び出し側が出どころを追えなくなるため、モジュールごと公開する。
#[path = "sky/atmosphere.rs"]
pub mod atmosphere;
#[path = "sky/derive.rs"]
mod derive;
#[path = "sky/skyview_key.rs"]
mod skyview_key;
#[path = "sky/世界の空の宣言def.rs"]
mod 世界の空の宣言def;
#[path = "sky/世界の間接照明の方式def.rs"]
mod 世界の間接照明の方式def;
#[path = "sky/代表天頂余弦def.rs"]
mod 代表天頂余弦def;
#[path = "sky/天球の幾何条件def.rs"]
mod 天球の幾何条件def;
#[path = "sky/天空状態def.rs"]
mod 天空状態def;
#[path = "sky/天空状態の計算errordef.rs"]
mod 天空状態の計算errordef;
#[path = "sky/太陽の位置.rs"]
mod 太陽の位置;
#[path = "sky/太陽光の導出係数def.rs"]
mod 太陽光の導出係数def;
#[path = "sky/太陽光強度def.rs"]
mod 太陽光強度def;
#[path = "sky/太陽光色def.rs"]
mod 太陽光色def;
#[path = "sky/太陽天頂区間def.rs"]
mod 太陽天頂区間def;
#[path = "sky/太陽天頂区間の跨ぎdef.rs"]
mod 太陽天頂区間の跨ぎdef;
#[path = "sky/太陽天頂区間の跨ぎの探索.rs"]
mod 太陽天頂区間の跨ぎの探索;
#[path = "sky/太陽方向def.rs"]
mod 太陽方向def;
#[path = "sky/影の有効性def.rs"]
mod 影の有効性def;
#[path = "sky/放射輝度色def.rs"]
mod 放射輝度色def;
#[path = "sky/既定値の定数.rs"]
mod 既定値の定数;
#[path = "sky/昼係数def.rs"]
mod 昼係数def;
#[path = "sky/昼夜の移り方の係数def.rs"]
mod 昼夜の移り方の係数def;
#[path = "sky/空と太陽の設定def.rs"]
mod 空と太陽の設定def;
#[path = "sky/空の描画設定def.rs"]
mod 空の描画設定def;
#[path = "sky/空中遠近キーdef.rs"]
mod 空中遠近キーdef;
#[path = "sky/跨ぎの方向def.rs"]
mod 跨ぎの方向def;
#[path = "sky/遠方環境キーdef.rs"]
mod 遠方環境キーdef;
#[path = "sky/間引きの刻みの設定def.rs"]
mod 間引きの刻みの設定def;
#[path = "sky/露出補正段def.rs"]
mod 露出補正段def;

#[cfg(test)]
#[path = "sky/天空状態の導出tests.rs"]
mod 天空状態の導出tests;
#[cfg(test)]
#[path = "sky/太陽の対称性tests.rs"]
mod 太陽の対称性tests;
#[cfg(test)]
#[path = "sky/太陽天頂区間tests.rs"]
mod 太陽天頂区間tests;
#[cfg(test)]
#[path = "sky/太陽天頂区間の跨ぎtests.rs"]
mod 太陽天頂区間の跨ぎtests;
#[cfg(test)]
#[path = "sky/昼夜の連続性tests.rs"]
mod 昼夜の連続性tests;
#[cfg(test)]
#[path = "sky/空と太陽の設定の値域tests.rs"]
mod 空と太陽の設定の値域tests;
#[cfg(test)]
#[path = "sky/空中遠近キーtests.rs"]
mod 空中遠近キーtests;

pub use ambient::環境光強度;
pub use derive::try_calc天空状態;
pub use skyview_key::スカイビューキー;
pub use 世界の空の宣言def::世界の空の宣言;
pub use 世界の間接照明の方式def::世界の間接照明の方式;
pub use 代表天頂余弦def::代表天頂余弦;
pub use 天球の幾何条件def::天球の幾何条件;
pub use 天空状態def::天空状態;
pub use 天空状態の計算errordef::天空状態の計算Error;
pub use 太陽光の導出係数def::太陽光の導出係数;
pub use 太陽光強度def::太陽光強度;
pub use 太陽光色def::太陽光色;
pub use 太陽天頂区間def::太陽天頂区間;
pub use 太陽天頂区間の跨ぎdef::{try_一日の区間の跨ぎを列挙する, 太陽天頂区間の跨ぎ};
pub use 太陽方向def::太陽方向;
pub use 影の有効性def::影の有効性;
pub use 放射輝度色def::放射輝度色;
pub use 昼係数def::昼係数;
pub use 昼夜の移り方の係数def::昼夜の移り方の係数;
pub use 空と太陽の設定def::空と太陽の設定;
pub use 空の描画設定def::空の描画設定;
pub use 空中遠近キーdef::空中遠近キー;
pub use 跨ぎの方向def::跨ぎの方向;
pub use 遠方環境キーdef::遠方環境キー;
pub use 間引きの刻みの設定def::間引きの刻みの設定;
pub use 露出補正段def::露出補正段;
