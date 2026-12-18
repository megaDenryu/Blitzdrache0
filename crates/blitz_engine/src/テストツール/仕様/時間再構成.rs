//! @purpose @see 時間再構成の値オブジェクトの仕様の回帰テスト。拒むものと受け入れるものを対で置く。拒む側だけを見ると、常に失敗を返す実装でも通ってしまうためである。
//! 参照: `_doc/設計/エンジンのAPI/blitz_engineのAPI_描画の準備.md`「10. 前のフレームを混ぜる」

#![allow(clippy::unwrap_used)]

use blitz_math::メートル;

use crate::テストツール::非有限の量test準備::演算で非有限のメートルを作る;
use crate::時間再構成::{ずらしの列の添字, ビュー空間の奥行き, 出現領域の相対許容, 動きベクトル, 画素を単位とするずらし, 画面上の位置, 線形色, 近傍の色の範囲};

#[test]
fn 画素を単位とするずらしは半画素の外と非数を拒み半画素の内側を受け入れる() {
    assert!(画素を単位とするずらし::try_new(0.5, 0.0).is_err());
    assert!(画素を単位とするずらし::try_new(0.0, -0.5).is_err());
    assert!(画素を単位とするずらし::try_new(f32::NAN, 0.0).is_err());
    assert!(画素を単位とするずらし::try_new(0.499, -0.499).is_ok());
}

#[test]
fn 画素を単位とするずらしは画素数が零の画面へ写せない() {
    let ずらし = 画素を単位とするずらし::try_new(0.25, -0.25).unwrap();
    assert!(ずらし.try_正規化装置座標へ写す(0, 1080).is_err());
    assert!(ずらし.try_正規化装置座標へ写す(1920, 0).is_err());
    assert!(ずらし.try_正規化装置座標へ写す(1920, 1080).is_ok());
}

#[test]
fn 画面上の位置は非有限を拒む() {
    assert!(画面上の位置::try_new(f32::INFINITY, 0.0).is_err());
    assert!(画面上の位置::try_new(0.0, f32::NAN).is_err());
    assert!(画面上の位置::try_new(-3.0, 3.0).is_ok());
}

#[test]
fn 画面の内側は縁を含む() {
    let 位置 = |横: f32, 縦: f32| 画面上の位置::try_new(横, 縦).unwrap();
    assert!(位置(-1.0, 1.0).画面の内側か());
    assert!(位置(1.0, -1.0).画面の内側か());
    assert!(!位置(1.0001, 0.0).画面の内側か());
    assert!(!位置(0.0, -1.0001).画面の内側か());
}

#[test]
fn 動きベクトルは非有限の成分を拒む() {
    assert!(動きベクトル::try_new(f32::NAN, 0.0).is_err());
    assert!(動きベクトル::try_new(0.0, f32::INFINITY).is_err());
    assert!(動きベクトル::try_new(3.0, -3.0).is_ok());
}

#[test]
fn ビュー空間の奥行きは正でない値と非有限を拒む() {
    assert!(ビュー空間の奥行き::try_new(メートル::new(0.0)).is_err());
    assert!(ビュー空間の奥行き::try_new(メートル::new(-1.0)).is_err());
    assert!(ビュー空間の奥行き::try_new(演算で非有限のメートルを作る(f32::INFINITY)).is_err());
    assert!(ビュー空間の奥行き::try_new(メートル::new(0.1)).is_ok());
}

#[test]
fn 出現領域の相対許容は値域の外を拒む() {
    assert!(出現領域の相対許容::try_new(0.0).is_err());
    assert!(出現領域の相対許容::try_new(1.0).is_err());
    assert!(出現領域の相対許容::try_new(f32::NAN).is_err());
    assert!(出現領域の相対許容::try_new(0.05).is_ok());
}

#[test]
fn ずらしの列の添字は列の長さ以上を拒む() {
    assert!(ずらしの列の添字::try_new(ずらしの列の添字::列の長さ()).is_err());
    assert!(ずらしの列の添字::try_new(ずらしの列の添字::列の長さ() - 1).is_ok());
}

#[test]
fn 近傍の色の範囲は近傍が空のとき拒む() {
    assert!(近傍の色の範囲::try_from近傍(&[]).is_err());
    assert!(近傍の色の範囲::try_from近傍(&[線形色::try_new(0.5, 0.5, 0.5).unwrap()]).is_ok());
}

#[test]
fn 線形色は非有限と負を拒む() {
    assert!(線形色::try_new(f32::NAN, 0.0, 0.0).is_err());
    assert!(線形色::try_new(0.0, -0.1, 0.0).is_err());
    assert!(線形色::try_new(0.0, 0.0, f32::INFINITY).is_err());
    assert!(線形色::try_new(0.0, 0.0, 1000.0).is_ok());
}
