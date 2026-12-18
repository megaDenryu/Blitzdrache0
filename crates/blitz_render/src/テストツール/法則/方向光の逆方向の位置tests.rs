//! @see 参照: `_doc/設計/エンジンのAPI/blitz_renderのAPI.md`「6. 光・影の多段・点光源の影」

#![allow(clippy::unwrap_used)]

use crate::{光強度, 光色, 方向光入力};
use blitz_math::メートル;

#[test]
fn 方向光の逆方向へ離れた位置は正規化した向きと逆へ指定距離だけ離れる() {
    let 光 = 方向光入力::try_new(-1.0, 0.0, 0.0, 光色::try_new(1.0, 1.0, 1.0).unwrap(), 光強度::try_new(1.0).unwrap()).unwrap();
    let 位置 = 光.逆方向へ離れた位置(メートル::new(10.0));
    // @proof 軸方向の長さ1の正規化と、10の符号の反転は厳密である。
    assert_eq!([位置.x().値(), 位置.y().値(), 位置.z().値()], [10.0, 0.0, 0.0]);
}
