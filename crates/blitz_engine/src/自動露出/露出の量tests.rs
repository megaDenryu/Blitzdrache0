//! EVの量の値オブジェクトの検査。値域の外を拒むことと、段の差を採る向きが取り違わないことを見る。

#![allow(clippy::unwrap_used)]

use super::{ビンの添字, 対数輝度, 正の相対輝度, 添字の重み付き総和, 画素件数};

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

#[test]
fn 添字の重み付き総和は足す順に依らず同じ整数になる() {
    let 組 = [(3u8, 7u32), (100, 5), (64, 900_000)];
    let 昇順 = 組.iter().fold(添字の重み付き総和::零(), |和, (位置, 件数)| 和.足す(画素件数::new(*件数), ビンの添字::try_new(*位置).unwrap()));
    let 降順 = 組.iter().rev().fold(添字の重み付き総和::零(), |和, (位置, 件数)| 和.足す(画素件数::new(*件数), ビンの添字::try_new(*位置).unwrap()));
    assert_eq!(昇順, 降順);
    assert_eq!(昇順.値(), 3 * 7 + 100 * 5 + 64 * 900_000);
}
