//! @see 参照: `_doc/設計/エンジンのAPI/blitz_renderのAPI.md`「8. クラスタ多光源」

#![allow(clippy::unwrap_used)]

use crate::クラスタ多光源::*;
use crate::光強度;

#[test]
fn クラスタの推奨の影響半径は正の半径を作れない強度を拒む() {
    assert!(try_calc強度と打ち切りの閾値から推奨の影響半径(光強度::try_new(0.0).unwrap(), 打ち切りの閾値::try_new(1.0).unwrap()).is_err());
}
