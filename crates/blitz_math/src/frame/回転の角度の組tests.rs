//! 回転の角度の組の試験。有限でない角度を拒むことを確かめる。

use super::space::{ローカル, ワールド};
use super::回転の角度の組def::回転の角度の組;
use super::符号付きの座標軸def::符号付きの座標軸;
use crate::units::ラジアン;

#[test]
fn 有限でない角度を拒む() {
    let 角度の組 = 回転の角度の組::default().with軸まわりの角度(符号付きの座標軸::第三軸の正, ラジアン::from検査なしの値(f32::NAN));
    assert!(角度の組.try_toクォータニオン::<ローカル, ワールド>().is_err());
}
