//! @see 参照: `_doc/設計/エンジンのAPI/blitz_renderのAPI.md`「7. 大気・遠方環境・間接照明」

#![allow(clippy::unwrap_used)]

use crate::遠方環境::derived::粗さ;

#[test]
fn 遠方環境の粗さから計算する分布の広がりは粗さの2乗である() {
    // @proof 0.5とその2乗0.25は2の冪であり、乗算は厳密である。
    assert_eq!(粗さ::try_new(0.5).unwrap().分布の広がり(), 0.25);
}
