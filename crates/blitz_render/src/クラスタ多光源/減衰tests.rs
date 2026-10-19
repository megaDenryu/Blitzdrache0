//! 影響半径の拒否の検査。有限かつ正でない半径を拒むことを見る。
//! 減衰の窓の法則と決定性は`テストツール`の法則と決定性が持つ。

#![allow(clippy::unwrap_used)]

use super::影響半径def::影響半径;
use blitz_math::メートル;

#[test]
fn 影響半径は有限かつ正でなければ作れない() {
    assert!(影響半径::try_new(メートル::new(0.0)).is_err());
    assert!(影響半径::try_new(メートル::new(-1.0)).is_err());
    assert!(影響半径::try_new(メートル::new(1.0) * f32::INFINITY).is_err());
    assert!(影響半径::try_new(メートル::new(1.0) * f32::NAN).is_err());
}
