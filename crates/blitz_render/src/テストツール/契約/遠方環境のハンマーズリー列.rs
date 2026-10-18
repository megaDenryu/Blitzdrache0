//! ハンマーズリー列の第二成分がビットの逆順であり、shaders/hammersley.slangの写しと同じ列を返す契約。

use crate::遠方環境::derived::calcハンマーズリー標本;

#[test]
fn 第二成分はビットの逆順である() {
    assert_eq!(calcハンマーズリー標本(1, 8)[1], 0.5);
    assert_eq!(calcハンマーズリー標本(2, 8)[1], 0.25);
    assert_eq!(calcハンマーズリー標本(3, 8)[1], 0.75);
}
