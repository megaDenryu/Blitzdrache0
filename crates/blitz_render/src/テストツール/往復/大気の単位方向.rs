//! @contract 単位方向が受けた成分をビットのまま保つ往復の回帰テスト。許容幅の内側の成分は、正規化し直されずにそのまま読み出せる。

#![allow(clippy::unwrap_used)]

use crate::atmosphere::quantity::単位方向::{倍精度の正規化の許容幅, 単位方向, 単精度の正規化の許容幅};

#[test]
fn 単精度の許容幅の内側では広げた成分のビットを保つ() {
    // @explain 1の前後で許容幅の直内にある単精度の値。長さの二乗は厳密な1ではない。
    for 東 in [f32::from_bits(1.0_f32.to_bits() - 83), f32::from_bits(1.0_f32.to_bits() + 41)] {
        let 成分 = [東, -0.0_f32, 0.0];
        let 長さ二乗 = f64::from(東) * f64::from(東);
        assert_ne!(長さ二乗, 1.0);
        assert!((長さ二乗 - 1.0).abs() < 単精度の正規化の許容幅);
        let 方向 = 単位方向::try_単精度の成分をそのまま倍精度にして生成する(成分[0], 成分[1], 成分[2]).unwrap();
        assert_eq!(方向.生値().map(f64::to_bits), 成分.map(f64::from).map(f64::to_bits));
    }
    let 方向 = 単位方向::try_単精度の成分をそのまま倍精度にして生成する(0.6, 0.8, -0.0).unwrap();
    assert_eq!(方向.生値().map(f64::to_bits), [0.6_f32, 0.8, -0.0].map(f64::from).map(f64::to_bits));
}

#[test]
fn 倍精度の許容幅の内側では成分のビットを保つ() {
    for 成分 in [[0.6_f64, 0.8, -0.0], [1.0 + 4.0e-13, -0.0, 0.0], [1.0 - 4.0e-13, 0.0, 0.0]] {
        let 長さ二乗: f64 = 成分.iter().map(|値| 値 * 値).sum();
        assert!((長さ二乗 - 1.0).abs() < 倍精度の正規化の許容幅);
        let 方向 = 単位方向::try_倍精度の成分をそのまま保持して生成する(成分).unwrap();
        assert_eq!(方向.生値().map(f64::to_bits), 成分.map(f64::to_bits));
    }
}
