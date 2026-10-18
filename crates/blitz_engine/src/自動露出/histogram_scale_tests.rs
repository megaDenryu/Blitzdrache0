//! 制定した目盛と線形の境界値の検査。どの輝度がどのビンへ入るかを、境界ちょうどの値まで含めて見る。

#![allow(clippy::unwrap_used)]

use super::histogram_scale::ビンが覆う対数輝度の幅;
use super::{calcビンの添字, ビンの添字, 最後のビンの添字};
use crate::テストツール::自動露出test準備::正の輝度;

#[test]
fn 範囲の外の輝度は捨てずに端のビンへ張り付く() {
    assert_eq!(calcビンの添字(正の輝度(f32::MIN_POSITIVE)).値(), 0);
    assert_eq!(calcビンの添字(正の輝度(1.0e30)).値(), 最後のビンの添字);
}

#[test]
fn ビンの添字は範囲の外を拒む() {
    assert!(ビンの添字::try_new(最後のビンの添字).is_ok());
    assert!(ビンの添字::try_new(最後のビンの添字 + 1).is_err());
}

#[test]
fn 代表する対数輝度は区間の中央である() {
    let 添字 = ビンの添字::try_new(64).unwrap();
    assert_eq!(添字.代表する対数輝度().値(), 添字.区間の下端の対数輝度().値() + ビンが覆う対数輝度の幅 * 0.5);
}
