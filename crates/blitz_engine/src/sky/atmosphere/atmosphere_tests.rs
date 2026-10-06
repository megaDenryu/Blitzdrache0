//! 大気媒体の物理定数の検証の共通の器。検査そのものと、検査が使う物理定数の変形の組み立ては子モジュールが持ち、
//! ここには全検査が使う長さの組み立てだけを置く。

#![allow(clippy::unwrap_used)]

mod component_variants;
mod static_key_tests;
#[path = "atmosphere_tests/一つだけ替えた大気媒体の物理定数の作成.rs"]
mod 一つだけ替えた大気媒体の物理定数の作成;
#[path = "atmosphere_tests/大気媒体の各成分の不変条件の試験.rs"]
mod 大気媒体の各成分の不変条件の試験;

use blitz_math::メートル;

fn m(値: f32) -> メートル {
    メートル::生成する(値)
}
