//! @explain @coupled @see @contract 大気媒体の物理定数: その世界の大気が何でできているかを、時刻に依存しない形で表した物理定数の語彙。
//! 事前計算のベイク済み画像(透過率・多重散乱・スカイビュー・空中遠近)の生成入力であり、
//! 時刻から導く天空状態とは別の軸で持つ。ここにあるのは値と不変条件だけであり、ベイク済み画像を作る数学は
//! `blitz_render`の大気数学が持つ。
//! 参照: `_doc/設計/空と日照と遠距離シャドウ.md`「大気のベイク済み画像方式の設計(第7段で実装する)」

#[path = "atmosphere/asymmetry.rs"]
mod asymmetry;
#[path = "atmosphere/キー畳み込みdef.rs"]
mod キー畳み込みdef;
#[path = "atmosphere/ミー成分def.rs"]
mod ミー成分def;
#[path = "atmosphere/レイリー成分def.rs"]
mod レイリー成分def;
#[path = "atmosphere/吸収成分def.rs"]
mod 吸収成分def;
#[path = "atmosphere/地表反射率.rs"]
mod 地表反射率;
#[path = "atmosphere/大気媒体の物理定数def.rs"]
mod 大気媒体の物理定数def;
#[path = "atmosphere/大気静的キーdef.rs"]
mod 大気静的キーdef;
#[path = "atmosphere/密度分布def.rs"]
mod 密度分布def;
#[path = "atmosphere/密度分布層def.rs"]
mod 密度分布層def;
#[path = "atmosphere/惑星形状def.rs"]
mod 惑星形状def;
#[path = "atmosphere/消散係数.rs"]
mod 消散係数;

#[cfg(test)]
#[path = "atmosphere/大気tests.rs"]
mod 大気tests;

pub use asymmetry::位相非対称係数;
pub use ミー成分def::ミー成分;
pub use レイリー成分def::レイリー成分;
pub use 吸収成分def::吸収成分;
pub use 地表反射率::地表反射率RGB;
pub use 大気媒体の物理定数def::大気媒体の物理定数;
pub use 大気静的キーdef::大気静的キー;
pub use 密度分布def::密度分布;
pub use 密度分布層def::密度分布層;
pub use 惑星形状def::惑星形状;
pub use 消散係数::消散係数RGB;
