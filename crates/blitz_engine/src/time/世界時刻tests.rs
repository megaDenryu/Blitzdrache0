//! 世界時刻から一日内時刻への還元の検査。負の時刻の循環と日境界の一致を固定する。

#![allow(clippy::unwrap_used)]

use blitz_math::{大域秒, 秒};

use super::{一日の長さ, 世界時刻, 時刻の計算Error};

fn 時刻(秒数: f64) -> 世界時刻 {
    世界時刻::try_new(大域秒::new(秒数)).unwrap()
}

#[test]
fn 非有限の世界時刻は拒む() {
    assert_eq!(世界時刻::try_new(大域秒::new(f64::INFINITY)), Err(時刻の計算Error::世界時刻が非有限));
    assert_eq!(世界時刻::try_new(大域秒::new(f64::NAN)), Err(時刻の計算Error::世界時刻が非有限));
}

#[test]
fn 正でない一日の長さは拒む() {
    assert_eq!(一日の長さ::try_new(秒::new(0.0)), Err(時刻の計算Error::一日の長さが正でない));
    assert_eq!(一日の長さ::try_new(秒::new(-1.0)), Err(時刻の計算Error::一日の長さが正でない));
}

/// 負のゼロは値としては0と等しいが、表示すると別の文字列になり日境界の一致検査を取り違えさせる。
#[test]
fn 周期の整数倍だけ前の時刻は正のゼロになる() {
    let 一日 = 一日の長さ::地球の一日();
    let 経過 = 時刻(-86_400.0).try_一日内時刻へ(一日).unwrap().一日の始まりからの経過();
    assert!(経過.値().is_sign_positive(), "一日内時刻の経過が負のゼロになった");
}
