//! 投影の契約が作れない入力を型付きの失敗で拒むことのテスト。

#![allow(clippy::unwrap_used)]

use blitz_math::メートル;

use super::投影の契約def::投影の契約;
use crate::クラスタ多光源::影響半径;

/// 影響半径が近面以下なら型付きの失敗になる。既定値で黙って埋めない。
#[test]
fn 影響半径が近面以下なら契約を作れない() {
    let 半径 = 影響半径::try_new(メートル::new(0.01)).unwrap();
    assert!(投影の契約::try_from影響半径(半径).is_err());
}
