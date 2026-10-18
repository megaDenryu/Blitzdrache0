//! 大気媒体の物理定数の検証の共通の器。検査そのものと、検査が使う物理定数の変形の組み立ては子モジュールが持ち、
//! ここには全検査が使う長さの組み立てだけを置く。

#![allow(clippy::unwrap_used)]

#[path = "大気tests/大気媒体の各成分の不変条件tests.rs"]
mod 大気媒体の各成分の不変条件tests;
#[path = "大気tests/大気静的キーtests.rs"]
mod 大気静的キーtests;

use blitz_math::メートル;

fn m(値: f32) -> メートル {
    メートル::new(値)
}
