//! 露出の量の法則の回帰テスト。担当するのは、正の相対輝度から採る対数輝度が2の対数であることと、写すための補正段が写す先の明るさの向きに従うことである。

#![allow(clippy::unwrap_used)]

use crate::自動露出::正の相対輝度;

#[test]
fn 正の相対輝度から採る対数輝度は2の対数である() {
    assert_eq!(正の相対輝度::try_new(1.0).unwrap().対数輝度で表す().値(), 0.0);
    assert_eq!(正の相対輝度::try_new(0.25).unwrap().対数輝度で表す().値(), -2.0);
    assert!(正の相対輝度::try_new(f32::MIN_POSITIVE).unwrap().対数輝度で表す().値().is_finite());
}

#[test]
fn 写すための補正段は写す先が明るいほど正になる() {
    let 暗い = 正の相対輝度::try_new(0.25).unwrap().対数輝度で表す();
    let 明るい = 正の相対輝度::try_new(1.0).unwrap().対数輝度で表す();
    assert_eq!(暗い.try_写すための補正段(明るい).unwrap().値(), 2.0);
    assert_eq!(明るい.try_写すための補正段(暗い).unwrap().値(), -2.0);
}
