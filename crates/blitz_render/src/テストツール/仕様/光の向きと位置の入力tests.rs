//! @see 参照: `_doc/設計/エンジンのAPI/blitz_renderのAPI.md`「6. 光・影の多段・点光源の影」

#![allow(clippy::unwrap_used)]

use crate::クラスタ多光源::影響半径;
use crate::{ライティング入力Error, 光強度, 光色, 方向光入力, 点光源の可視性, 点光源入力};
use blitz_math::{メートル, 大域メートル, 大域ワールド位置};

#[test]
fn 方向光は零の向きを拒む() {
    assert!(matches!(
        方向光入力::try_new(0.0, 0.0, 0.0, 光色::try_new(1.0, 1.0, 1.0).unwrap(), 光強度::try_new(1.0).unwrap()),
        Err(ライティング入力Error::方向不正)
    ));
}
#[test]
fn 点光源は非有限の位置を拒む() {
    let 位置 = 大域ワールド位置::new(大域メートル::new(1.0) * f64::NAN, 大域メートル::new(0.0), 大域メートル::new(0.0));
    assert!(matches!(
        点光源入力::try_new(位置, 光色::try_new(1.0, 1.0, 1.0).unwrap(), 光強度::try_new(1.0).unwrap(), 影響半径::try_new(メートル::new(10.0)).unwrap(), 点光源の可視性::影なし),
        Err(ライティング入力Error::点光源位置不正)
    ));
}
