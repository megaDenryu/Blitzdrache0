//! @purpose @see 自動露出の値オブジェクトの仕様の回帰テスト。拒む側だけを見ると、常に失敗を返す実装でも通ってしまうため、受け入れる側を対に置く。
//! 参照: `_doc/設計/エンジンのAPI/blitz_engineのAPI_描画の準備.md`「9.1 自動露出」

#![allow(clippy::unwrap_used)]

use crate::自動露出::{ビンの添字, 最後のビンの添字, 画素の割合, 画素件数, 目標中間灰, 自動補正段の上下限, 自動露出の計算Error, 補正段毎秒};

#[test]
fn ビンの添字は最後のビンの添字を超える値を拒む() {
    assert!(ビンの添字::try_new(最後のビンの添字).is_ok());
    assert!(ビンの添字::try_new(最後のビンの添字 + 1).is_err());
}

#[test]
fn 自動補正段の上下限は下限が上限を上回る組を拒む() {
    assert_eq!(自動補正段の上下限::try_from段の値(2.0, -2.0), Err(自動露出の計算Error::上下限の順序が逆 { 下限: 2.0, 上限: -2.0 }));
    assert!(自動補正段の上下限::try_from段の値(-2.0, -2.0).is_ok());
}

#[test]
fn 自動補正段の上下限は非有限の端を拒む() {
    for 端 in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(自動補正段の上下限::try_from段の値(端, 6.0).is_err(), "下限{端}を拒まなかった");
        assert!(自動補正段の上下限::try_from段の値(-4.0, 端).is_err(), "上限{端}を拒まなかった");
    }
}

#[test]
fn 目標中間灰は0以下と非有限を拒む() {
    for 値 in [0.0, -0.18, f32::NAN, f32::INFINITY] {
        assert!(目標中間灰::try_new(値).is_err(), "{値}を拒まなかった");
    }
}

#[test]
fn 補正段毎秒は0以下と非有限を拒む() {
    for 値 in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert!(補正段毎秒::try_new(値).is_err(), "{値}を拒まなかった");
    }
}

#[test]
fn 画素の割合は値域の外と分母が零件の比を拒む() {
    for 値 in [-0.1, 1.1, f32::NAN] {
        assert!(画素の割合::try_new(値).is_err(), "{値}を拒まなかった");
    }
    assert_eq!(画素の割合::try_new(0.25).unwrap().百分率(), 25.0);
    assert_eq!(画素の割合::try_from件数の比(画素件数::new(1), 画素件数::零件()), Err(自動露出の計算Error::割合の分母が零件));
}
