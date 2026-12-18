//! @purpose @see @explain 時刻の型とゲーム時計の仕様の回帰テスト。
//! 参照: `_doc/設計/エンジンのAPI/blitz_engineのAPI_描画の準備.md`「3. 時刻」
//!
//! 時計の進みの比較は厳密に出る。60 × 2 と 7.5 × 1 は倍精度で丸めずに表せる。

#![allow(clippy::unwrap_used)]

use blitz_math::{大域秒, 秒};

use crate::time::{ゲーム時計, 一日の長さ, 一日内時刻, 世界時刻, 時刻の計算Error, 時計進行状態, 時間倍率};

fn 紀元から倍率で進む時計(倍率: f64) -> ゲーム時計 {
    ゲーム時計::new(世界時刻::紀元(), 時間倍率::try_new(倍率).unwrap())
}

#[test]
fn 一日内時刻は一日の長さ以上の経過と負の経過を拒み一日の始まりと一日の長さ未満を受け入れる() {
    let 一日 = 一日の長さ::try_new(秒::new(100.0)).unwrap();
    assert_eq!(一日内時刻::try_new(秒::new(100.0), 一日), Err(時刻の計算Error::一日内時刻が範囲外));
    assert_eq!(一日内時刻::try_new(秒::new(-1.0), 一日), Err(時刻の計算Error::一日内時刻が範囲外));
    assert!(一日内時刻::try_new(秒::new(0.0), 一日).is_ok());
    assert!(一日内時刻::try_new(秒::new(99.5), 一日).is_ok());
}

#[test]
fn 世界時刻は非有限の値を拒む() {
    assert_eq!(世界時刻::try_new(大域秒::new(1.0) * f64::INFINITY), Err(時刻の計算Error::世界時刻が非有限));
    assert_eq!(世界時刻::try_new(大域秒::new(1.0) * f64::NAN), Err(時刻の計算Error::世界時刻が非有限));
}

#[test]
fn 一日の長さは正でない値を拒む() {
    assert_eq!(一日の長さ::try_new(秒::new(0.0)), Err(時刻の計算Error::一日の長さが正でない));
    assert_eq!(一日の長さ::try_new(秒::new(-1.0)), Err(時刻の計算Error::一日の長さが正でない));
}

#[test]
fn 時間倍率は負の値と非有限の値を拒む() {
    assert!(時間倍率::try_new(-1.0).is_err());
    assert!(時間倍率::try_new(f64::NAN).is_err());
}

#[test]
fn 進行中のゲーム時計は実時間の経過に倍率を掛けた世界時間だけ時刻を進める() {
    let mut 倍率つきの時計 = 紀元から倍率で進む時計(60.0);
    倍率つきの時計.try_進める(大域秒::new(2.0)).unwrap();
    assert_eq!(倍率つきの時計.現在時刻().紀元からの経過().値(), 120.0);
    let mut 等速の時計 = ゲーム時計::new(世界時刻::紀元(), 時間倍率::等速());
    等速の時計.try_進める(大域秒::new(7.5)).unwrap();
    assert_eq!(等速の時計.現在時刻().紀元からの経過().値(), 7.5);
}

#[test]
fn 停止中のゲーム時計は時刻を進めない() {
    let mut 時計 = 紀元から倍率で進む時計(1.0);
    時計.停止する();
    時計.try_進める(大域秒::new(10.0)).unwrap();
    assert_eq!(時計.進行状態(), 時計進行状態::停止中);
    assert_eq!(時計.現在時刻().紀元からの経過().値(), 0.0);
}

#[test]
fn set時刻は進行と独立に任意の時刻へ書き換える() {
    let mut 時計 = 紀元から倍率で進む時計(1.0);
    let 目標 = 世界時刻::try_new(大域秒::new(-86_400.0)).unwrap();
    時計.set時刻(目標);
    assert_eq!(時計.現在時刻(), 目標);
}
