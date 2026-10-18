//! 頂点の原点からの距離の上限が、正の有限値でない値を拒むことを確かめる。

#![allow(clippy::unwrap_used)]

use blitz_math::メートル;

use crate::描画シーン素材def::頂点の原点からの距離の上限;

#[test]
fn 正の有限値でない距離の上限を拒む() {
    for 値 in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert!(頂点の原点からの距離の上限::try_new(メートル::new(1.0) * 値).is_err());
    }
}
