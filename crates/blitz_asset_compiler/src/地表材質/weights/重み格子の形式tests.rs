//! 地表材質の重み格子の入力の拒否と先頭の層の既定の検査。

#![allow(clippy::unwrap_used)]

use crate::テストツール::地表材質の重み格子test準備::{calc非対称な格子, 一辺};
use blitz_terrain_bake::{地表層の数, 地表材質の重み格子, 地表材質の重み格子エラー, 地表材質の重み格子諸元};

#[test]
fn 範囲の外の標本を引くと型付きエラーになる() {
    let 格子 = calc非対称な格子();
    assert!(matches!(格子.try_標本の重み(一辺, 0), Err(地表材質の重み格子エラー::標本添字範囲外 { .. })));
}

#[test]
fn 塗られていない格子は先頭の層だけが満量である() {
    let 諸元 = 地表材質の重み格子諸元::try_new(一辺).unwrap();
    let 格子 = 地表材質の重み格子::try_from諸元の先頭の層だけの塗り潰し(諸元).unwrap();
    assert_eq!(格子.バイト列().len(), 諸元.try_本体のバイト数().unwrap());
    for z in 0..一辺 {
        for x in 0..一辺 {
            assert_eq!(格子.try_標本の重み(x, z).unwrap(), [255, 0, 0, 0]);
        }
    }
}

#[test]
fn バイト数が諸元と合わない格子を拒む() {
    let 諸元 = 地表材質の重み格子諸元::try_new(一辺).unwrap();
    assert!(matches!(地表材質の重み格子::try_new(諸元, vec![0; 地表層の数]), Err(地表材質の重み格子エラー::バイト数不一致 { .. })));
}

#[test]
fn 高さ格子と標本数が食い違えば拒む() {
    let 格子 = calc非対称な格子();
    assert!(格子.check高さ格子の格子点数との一致(一辺).is_ok());
    assert!(matches!(格子.check高さ格子の格子点数との一致(一辺 + 1), Err(地表材質の重み格子エラー::高さ格子と標本数が食い違う { .. })));
}
