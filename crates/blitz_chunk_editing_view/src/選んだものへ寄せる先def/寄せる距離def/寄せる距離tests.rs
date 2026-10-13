//! 寄せる距離の試験。有限の正の長さだけが作れることを確かめる。

use blitz_math::メートル;

use super::{寄せる距離, 寄せる距離の生成Error};

#[test]
fn 有限の正の長さから作れる() {
    assert_eq!(寄せる距離::try_new(メートル::new(40.0)).map(寄せる距離::長さ), Ok(メートル::new(40.0)));
}

#[test]
fn ゼロと負と無限と数でない値は拒む() {
    for 長さ in [0.0, -1.0, f32::INFINITY, f32::NAN] {
        assert!(matches!(寄せる距離::try_new(メートル::new(長さ)), Err(寄せる距離の生成Error::有限の正の長さでない { .. })), "{長さ} を拒まなかった");
    }
}
