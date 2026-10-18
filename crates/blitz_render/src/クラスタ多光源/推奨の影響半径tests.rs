//! 推奨の影響半径の拒否の検査。閾値に届かない強度と有限かつ正でない閾値を拒むことを見る。
//! 推奨の半径の値の法則は`テストツール`の法則が持つ。

#![allow(clippy::unwrap_used)]

use super::打ち切りの閾値def::打ち切りの閾値;
use super::推奨の影響半径::try_calc強度と打ち切りの閾値から推奨の影響半径;
use crate::ライティング入力def::光強度;

/// 閾値に対して強度が小さすぎると正の半径が立たない。既定値を黙って入れず、失敗として返す。
#[test]
fn 強度が閾値に届かないときは推奨の半径を作れない() {
    let 結果 = try_calc強度と打ち切りの閾値から推奨の影響半径(光強度::try_new(0.0).unwrap(), 打ち切りの閾値::try_new(1.0).unwrap());
    assert!(結果.is_err());
}

#[test]
fn 打ち切りの閾値は有限かつ正でなければ作れない() {
    assert!(打ち切りの閾値::try_new(0.0).is_err());
    assert!(打ち切りの閾値::try_new(-1.0).is_err());
    assert!(打ち切りの閾値::try_new(f32::INFINITY).is_err());
    assert!(打ち切りの閾値::try_new(f32::NAN).is_err());
}
