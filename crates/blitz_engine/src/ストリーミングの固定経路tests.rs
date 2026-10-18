use blitz_math::大域メートル;

use crate::テストツール::チャンク格子test準備::非有限も作れる大域メートル;
use crate::テストツール::固定経路test準備::位置;
use crate::{固定経路, 固定経路の生成Error};

#[test]
fn 端点が同じなら向きを決められないため拒否する() {
    let 端点 = 位置(0.0);
    assert_eq!(固定経路::try_new(端点, 端点, 大域メートル::new(5.0)).err(), Some(固定経路の生成Error::端点一致));
}

#[test]
fn 移動量が正でなければ拒否する() {
    for 移動量 in [0.0, -5.0, f64::NAN] {
        assert_eq!(固定経路::try_new(位置(-150.0), 位置(250.0), 非有限も作れる大域メートル(移動量)).err(), Some(固定経路の生成Error::移動量不正));
    }
}

#[test]
fn 端点が非有限なら拒否する() {
    assert_eq!(固定経路::try_new(位置(f64::INFINITY), 位置(250.0), 大域メートル::new(5.0)).err(), Some(固定経路の生成Error::端点非有限));
}
