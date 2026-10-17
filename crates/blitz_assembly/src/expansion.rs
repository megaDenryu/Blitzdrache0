//! 手順から部品ごとの配置表を作る展開。カタログと組み立て手順を受け取り、描画対象の単位になる配置表を返す。
//!
//! この束が知ってよいのは`joint`と`part`と`mating`と`blitz_engine`の`個体配置`だけである。
//! glTFもファイルも時刻も乱数の外部の源も知らない純粋計算であり、同じ入力からは常に同じ配置表が出る。
//!
//! **段2の手順はまだ乱数の種を持たない。** 段3で規則を導入し、壁の面ごとに窓壁か扉壁かを種から選ぶようになったとき、
//! 規則がこの手順を生む形になる。
//! 参照: `_doc/設計/部品カタログと接合点.md`「部品カタログと展開器」

mod error;
mod expander;
mod frame_extension;
mod instruction;
mod rule;
#[path = "expansion/はめ口へ入れるものdef.rs"]
mod はめ口へ入れるものdef;
#[path = "expansion/一間四方の骨格の手順の組み手def.rs"]
mod 一間四方の骨格の手順の組み手def;
#[path = "expansion/一間四方の骨格の規則def.rs"]
mod 一間四方の骨格の規則def;
#[path = "expansion/候補を引く器def.rs"]
mod 候補を引く器def;
#[path = "expansion/壁の外面の飾りdef.rs"]
mod 壁の外面の飾りdef;
#[path = "expansion/壁面の選択肢.rs"]
mod 壁面の選択肢;
#[path = "expansion/家の規則def.rs"]
mod 家の規則def;
#[path = "expansion/幹の節数def.rs"]
mod 幹の節数def;
#[path = "expansion/手順の組み手def.rs"]
mod 手順の組み手def;
#[path = "expansion/指示の並びの組み手def.rs"]
mod 指示の並びの組み手def;
#[path = "expansion/木の手順の組み手def.rs"]
mod 木の手順の組み手def;
#[path = "expansion/木の規則def.rs"]
mod 木の規則def;
#[path = "expansion/木の部品.rs"]
mod 木の部品;
#[path = "expansion/枝の選択肢.rs"]
mod 枝の選択肢;
#[path = "expansion/生成の種def.rs"]
mod 生成の種def;
#[path = "expansion/置いた部品def.rs"]
mod 置いた部品def;
#[path = "expansion/置かれた骨格の仕上げ係def.rs"]
mod 置かれた骨格の仕上げ係def;
#[path = "expansion/規則のerror.rs"]
mod 規則のerror;
#[path = "expansion/選択肢の添字.rs"]
mod 選択肢の添字;
#[path = "expansion/部品ごとの配置def.rs"]
mod 部品ごとの配置def;
#[path = "expansion/部品ごとの配置の集約def.rs"]
mod 部品ごとの配置の集約def;
#[path = "expansion/部品ごとの配置表.rs"]
mod 部品ごとの配置表;
#[path = "expansion/飾りの上へ積み足す部品def.rs"]
mod 飾りの上へ積み足す部品def;
#[path = "expansion/骨格へ張る床def.rs"]
mod 骨格へ張る床def;

#[cfg(test)]
mod tree_scale_tests;
#[cfg(test)]
#[path = "expansion/壁面test準備.rs"]
mod 壁面test準備;
#[cfg(test)]
#[path = "expansion/展開tests.rs"]
mod 展開tests;
#[cfg(test)]
#[path = "expansion/展開test準備.rs"]
mod 展開test準備;
#[cfg(test)]
#[path = "expansion/展開の棄却tests.rs"]
mod 展開の棄却tests;
#[cfg(test)]
#[path = "expansion/木の形tests.rs"]
mod 木の形tests;
#[cfg(test)]
#[path = "expansion/木の規則test準備.rs"]
mod 木の規則test準備;
#[cfg(test)]
#[path = "expansion/積み重ねtests.rs"]
mod 積み重ねtests;
#[cfg(test)]
#[path = "expansion/規則tests.rs"]
mod 規則tests;
#[cfg(test)]
#[path = "expansion/集約tests.rs"]
mod 集約tests;
#[cfg(test)]
#[path = "expansion/骨格方式tests.rs"]
mod 骨格方式tests;

/// ベイ格子の変換が同じ規律で指示を積むための口。クレートの外へは出さない。
pub(crate) use 指示の並びの組み手def::指示の並びの組み手;

pub use error::組み立て手順の展開Error;
pub use expander::展開器;
pub use frame_extension::{継ぎ足しの指定, 骨格へ継ぎ足すもの};
pub use instruction::{接合の指示, 組み立て手順, 置いた部品の番号};
pub use rule::組み立て規則;
pub use はめ口へ入れるものdef::{はめ口の指定, はめ口へ入れるもの};
pub use 一間四方の骨格の規則def::一間四方の骨格の規則;
pub use 壁の外面の飾りdef::{壁の外面の飾り, 壁の外面の飾りの指定};
pub use 壁面の選択肢::{壁面の指定, 壁面の飾り};
pub use 家の規則def::{家の規則, 積む階};
pub use 幹の節数def::幹の節数;
pub use 木の規則def::木の規則;
pub use 木の部品::{幹の指定, 枝の指定, 葉房の指定};
pub use 枝の選択肢::{節ごとの枝の候補, 節の枝};
pub use 生成の種def::生成の種;
pub use 規則のerror::規則の生成Error;
pub use 部品ごとの配置def::部品ごとの配置;
pub use 部品ごとの配置の集約def::部品ごとの配置の集約;
pub use 部品ごとの配置表::{置いた配置, 部品ごとの配置List};
pub use 飾りの上へ積み足す部品def::飾りの上へ積み足す部品;
pub use 骨格へ張る床def::骨格へ張る床;
