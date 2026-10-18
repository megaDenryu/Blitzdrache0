//! 量の値オブジェクトが壊れた設定を拒むことを確かめる。担うのは、各量の値域の外と、順序が逆の組が
//! 型付きの失敗になることである。
//!
//! 受け付ける値の側も対で置く。拒む側だけを見ると、常に失敗を返す実装でも通ってしまう。

use blitz_math::メートル;

use crate::局所可視性補正::{ビュー空間の向き, 両側ぼかしの設定, 同一面の許容倍率, 局所可視度, 遮蔽の標本数, 遮蔽の深度バイアス, 遮蔽の距離減衰, 遮蔽半径};

#[test]
fn 局所可視度は値域の外を拒む() {
    assert!(局所可視度::try_new(1.5).is_err());
    assert!(局所可視度::try_new(-0.1).is_err());
    assert!(局所可視度::try_new(f32::NAN).is_err());
    assert!(局所可視度::try_new(0.5).is_ok());
}

#[test]
fn 遮蔽半径は正でない長さを拒む() {
    assert!(遮蔽半径::try_new(メートル::new(0.0)).is_err());
    assert!(遮蔽半径::try_new(メートル::new(-1.0)).is_err());
    assert!(遮蔽半径::try_new(メートル::new(1.0) * f32::INFINITY).is_err());
    assert!(遮蔽半径::try_new(メートル::new(0.5)).is_ok());
}

#[test]
fn 標本数は零と上限超えを拒む() {
    assert!(遮蔽の標本数::try_new(0).is_err());
    assert!(遮蔽の標本数::try_new(4096).is_err());
    assert!(遮蔽の標本数::try_new(16).is_ok());
}

#[test]
fn 同一面の許容倍率は1以下を拒む() {
    assert!(同一面の許容倍率::try_new(1.0).is_err());
    assert!(同一面の許容倍率::try_new(0.5).is_err());
    assert!(同一面の許容倍率::try_new(4.0).is_ok());
}

#[test]
fn 距離減衰は順序が逆の倍率を拒む() {
    assert!(遮蔽の距離減衰::try_new(2.0, 1.0).is_err());
    assert!(遮蔽の距離減衰::try_new(1.0, 1.0).is_err());
    assert!(遮蔽の距離減衰::try_new(-0.5, 2.0).is_err());
    assert!(遮蔽の距離減衰::try_new(1.0, 2.0).is_ok());
}

#[test]
fn ぼかしの画素半径は零と上限超えを拒む() {
    let 許容 = 同一面の許容倍率::try_new(2.0).unwrap();
    assert!(両側ぼかしの設定::try_new(0, 許容).is_err());
    assert!(両側ぼかしの設定::try_new(64, 許容).is_err());
    assert!(両側ぼかしの設定::try_new(2, 許容).is_ok());
}

#[test]
fn ビュー空間の向きは単位でない成分を拒む() {
    assert!(ビュー空間の向き::try_new([0.0, 0.0, 2.0]).is_err());
    assert!(ビュー空間の向き::try_new([0.0, 0.0, 0.0]).is_err());
    assert!(ビュー空間の向き::try_new([f32::NAN, 0.0, 1.0]).is_err());
    assert!(ビュー空間の向き::try_new([0.0, 0.0, 1.0]).is_ok());
}

#[test]
fn 深度バイアスは負の倍率を拒む() {
    assert!(遮蔽の深度バイアス::try_new(-1.0).is_err());
    assert!(遮蔽の深度バイアス::try_new(f32::NAN).is_err());
    assert!(遮蔽の深度バイアス::try_new(0.0).is_ok());
}
