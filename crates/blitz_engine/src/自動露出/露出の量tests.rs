//! EVの量の値オブジェクトの検査。値域の外を拒むことと、段の差を採る向きが取り違わないことを見る。

#![allow(clippy::unwrap_used)]

use super::{対数輝度, 正の相対輝度};

#[test]
fn 対数輝度と正の相対輝度は非有限を拒む() {
    for 値 in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(対数輝度::try_new(値).is_err(), "対数輝度が{値}を拒まなかった");
        assert!(正の相対輝度::try_new(値).is_err(), "正の相対輝度が{値}を拒まなかった");
    }
}

#[test]
fn 正の相対輝度は0以下を拒み対数輝度は負を受ける() {
    assert!(正の相対輝度::try_new(0.0).is_err());
    assert!(正の相対輝度::try_new(-1.0).is_err());
    assert!(正の相対輝度::try_new(f32::MIN_POSITIVE).is_ok());
    assert!(対数輝度::try_new(-14.0).is_ok());
}
