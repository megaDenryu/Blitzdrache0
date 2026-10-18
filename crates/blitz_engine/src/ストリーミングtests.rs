use blitz_math::大域メートル;

use crate::テストツール::チャンク格子test準備::{calc格子, 位置};
use crate::{チャンク格子, チャンク格子の計算Error};

#[test]
fn 不正寸法と非有限位置を型付きエラーにする() {
    assert!(matches!(チャンク格子::try_new(大域メートル::new(0.0)), Err(チャンク格子の計算Error::一辺不正)));
    let 格子 = calc格子(1.0);
    assert!(matches!(格子.try_calc必要集合(位置(f64::NAN, 0.0), 0), Err(チャンク格子の計算Error::位置非有限)));
}
