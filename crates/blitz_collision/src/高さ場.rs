//! 高さ場の衝突数学。担当するのは、升目の四隅の高さと升目の中の比から、描画が実際に張る2つの三角形の
//! 平面をそのまま読む区分線形の計算と、線分が地表に最初に当たる点を求める問い合わせと、
//! カプセルを掃引して地表に最初に触れるまでを求める問い合わせである。
//! 対角の張り方と三角形の選び方の正本がここにある。
//!
//! 単精度と倍精度の2系統を1つの式から出すのは、焼き込みが単精度(既に焼いた生成物のバイト列を変えないため)、
//! 実行中の問い合わせが倍精度(単精度の標本どうしの差が計算の途中で失われないため)であり、
//! それでも面の定義は1つでなければならないからである。式を2つ書くと、見えている地形と物理の地形がいつか離れる。
//! 線分の問い合わせは実行中にしか現れないため倍精度に固定する。
//! 参照: `_doc/設計/世界の形と衝突基盤.md`

#[path = "高さ場/軸ごとの升目の横断def.rs"]
mod 軸ごとの升目の横断def;
#[cfg(test)]
#[path = "高さ場/端の正準値tests.rs"]
mod 端の正準値tests;
#[path = "高さ場/カプセルの掃引.rs"]
mod カプセルの掃引;
#[path = "高さ場/升目の隅def.rs"]
mod 升目の隅def;
#[path = "高さ場/升目の四隅の高さdef.rs"]
mod 升目の四隅の高さdef;
#[path = "高さ場/升目の一辺def.rs"]
mod 升目の一辺def;
#[path = "高さ場/升目の中の当たりdef.rs"]
mod 升目の中の当たりdef;
#[path = "高さ場/升目の格子添字def.rs"]
mod 升目の格子添字def;
#[path = "高さ場/升目に居る区間の端def.rs"]
mod 升目に居る区間の端def;
#[path = "高さ場/升目の中の比def.rs"]
mod 升目の中の比def;
#[path = "高さ場/升目の中の線分の交差.rs"]
mod 升目の中の線分の交差;
#[path = "高さ場/升目の横断の走査def.rs"]
mod 升目の横断の走査def;
#[path = "高さ場/升目の四隅の高さの供給元def.rs"]
mod 升目の四隅の高さの供給元def;
#[path = "高さ場/高さ場の中の変位の求解.rs"]
mod 高さ場の中の変位の求解;
#[path = "高さ場/error.rs"]
mod error;
#[path = "高さ場/高さ場の中の変位def.rs"]
mod 高さ場の中の変位def;
#[path = "高さ場/高さ場の格子原点からの位置def.rs"]
mod 高さ場の格子原点からの位置def;
#[path = "高さ場/升目の地表の面def.rs"]
mod 升目の地表の面def;
#[cfg(test)]
#[path = "高さ場/地表の面tests.rs"]
mod 地表の面tests;
#[path = "高さ場/長さの上限.rs"]
mod 長さの上限;
#[cfg(test)]
#[path = "高さ場/長さの上限tests.rs"]
mod 長さの上限tests;
#[path = "高さ場/媒介変数の1次式def.rs"]
mod 媒介変数の1次式def;
#[path = "高さ場/高さ場の位置の生成errordef.rs"]
mod 高さ場の位置の生成errordef;
#[path = "高さ場/real.rs"]
mod real;
#[path = "高さ場/実数の升目の添字.rs"]
mod 実数の升目の添字;
#[path = "高さ場/線分の走査が調べた範囲def.rs"]
mod 線分の走査が調べた範囲def;
#[path = "高さ場/segment.rs"]
mod segment;
#[cfg(test)]
#[path = "高さ場/線分の境界tests.rs"]
mod 線分の境界tests;
#[cfg(test)]
#[path = "高さ場/線分の向きtests.rs"]
mod 線分の向きtests;
#[path = "高さ場/線分の問い合わせerrordef.rs"]
mod 線分の問い合わせerrordef;
#[path = "高さ場/線分が地表に最初に当たる点def.rs"]
mod 線分が地表に最初に当たる点def;
#[path = "高さ場/高さ場の線分の問い合わせdef.rs"]
mod 高さ場の線分の問い合わせdef;
#[cfg(test)]
#[path = "高さ場/線分の問い合わせtest準備.rs"]
mod 線分の問い合わせtest準備;
#[path = "高さ場/線分と高さ場の当たりの結果def.rs"]
mod 線分と高さ場の当たりの結果def;
#[cfg(test)]
#[path = "高さ場/線分の問い合わせtests.rs"]
mod 線分の問い合わせtests;
#[cfg(test)]
#[path = "高さ場/線分の走査tests.rs"]
mod 線分の走査tests;
#[cfg(test)]
#[path = "高さ場/共有する辺tests.rs"]
mod 共有する辺tests;
#[path = "高さ場/slope.rs"]
mod slope;
#[path = "高さ場/傾斜の向き.rs"]
mod 傾斜の向き;
#[cfg(test)]
#[path = "高さ場/傾斜の向きtests.rs"]
mod 傾斜の向きtests;
#[path = "高さ場/triangle.rs"]
mod triangle;
#[path = "高さ場/地表の単位向きdef.rs"]
mod 地表の単位向きdef;

pub use crate::solver::線分の媒介変数;
pub use カプセルの掃引::{
    カプセルが地表に最初に触れる点, カプセルの掃引と高さ場の接触の結果, カプセルの掃引の問い合わせError, 地表に触れた特徴, 掃引したカプセルの地表への接触, 掃引で動けた割合, 掃引の走査が調べた範囲, 高さ場のカプセルの掃引の問い合わせ,
    高さ場を掃引するカプセル, 高さ場を掃引するカプセルの半径の下限メートル,
};
pub use 升目の隅def::升目の隅;
pub use 升目の四隅の高さdef::{升目の四隅の高さ, 地表の高さの絶対値の上限メートル};
pub use 升目の一辺def::升目の一辺;
pub use 升目の格子添字def::升目の格子添字;
pub use 升目の中の比def::升目の中の比;
pub use 升目の四隅の高さの供給元def::升目の四隅の高さの供給元;
pub use error::升目の値の生成Error;
pub use 高さ場の中の変位def::高さ場の中の変位;
pub use 高さ場の格子原点からの位置def::高さ場の格子原点からの位置;
pub use 升目の地表の面def::升目の地表の面;
pub use 長さの上限::高さ場の問い合わせが受け付ける長さの絶対値の上限メートル;
pub use 高さ場の位置の生成errordef::高さ場の位置の生成Error;
pub use real::地表の平面の実数;
pub use 線分の走査が調べた範囲def::線分の走査が調べた範囲;
pub use segment::高さ場を貫く線分;
pub use 線分の問い合わせerrordef::線分の問い合わせError;
pub use 線分が地表に最初に当たる点def::{地表への最初の当たり, 線分が地表に最初に当たる点};
pub use 高さ場の線分の問い合わせdef::高さ場の線分の問い合わせ;
pub use 線分と高さ場の当たりの結果def::線分と高さ場の当たりの結果;
pub use slope::地表の傾き;
pub use triangle::升目の三角形;
pub use 地表の単位向きdef::地表の単位向き;
