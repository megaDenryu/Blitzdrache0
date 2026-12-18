//! @purpose テクスチャ格納形式の段のバイト数の契約の回帰テスト。担当するのは、RGBA8とBC1が段の寸法から格納バイト数を数える式と、BC1が非圧縮の8分の1になることである。

#![allow(clippy::unwrap_used)]

use crate::テクスチャの格納::テクスチャ格納形式;
use crate::テストツール::テクスチャ格納形式test準備::寸法;

#[test]
fn rgba8の段のバイト数は画素数の4倍() {
    assert_eq!(テクスチャ格納形式::RGBA8.try_calc縮小段の格納バイト数(寸法(5, 5)), Ok(100));
    assert_eq!(テクスチャ格納形式::RGBA8.try_calc縮小段の格納バイト数(寸法(1, 1)), Ok(4));
}

#[test]
fn bc1の段のバイト数はブロック数の8倍() {
    assert_eq!(テクスチャ格納形式::BC1.try_calc縮小段の格納バイト数(寸法(5, 5)), Ok(32));
    assert_eq!(テクスチャ格納形式::BC1.try_calc縮小段の格納バイト数(寸法(4, 4)), Ok(8));
    assert_eq!(テクスチャ格納形式::BC1.try_calc縮小段の格納バイト数(寸法(1, 1)), Ok(8));
    assert_eq!(テクスチャ格納形式::BC1.try_calc縮小段の格納バイト数(寸法(256, 256)), Ok(32768));
}

#[test]
fn bc1は非圧縮の8分の1のバイト数になる() {
    let 非圧縮 = テクスチャ格納形式::RGBA8.try_calc縮小段の格納バイト数(寸法(256, 256)).unwrap();
    let 圧縮 = テクスチャ格納形式::BC1.try_calc縮小段の格納バイト数(寸法(256, 256)).unwrap();
    assert_eq!(非圧縮 / 8, 圧縮);
}
