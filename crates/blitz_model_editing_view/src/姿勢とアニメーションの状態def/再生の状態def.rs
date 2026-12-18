//! @explain @coupled 再生の状態: 姿勢とアニメーションの状態の、再生しているか止まっているかの区別。
//! 再生を始める求めで再生している状態になり、再生を止める求めで止まっている状態になる(`姿勢とアニメーションの状態の変え方`)。再生位置を描画ごとに進めるのは、層6の時間軸の時計である。

use blitz_design::{MValueObject, M不変Data};

/// @proof 再生の状態とは、姿勢とアニメーションの状態の再生位置を、時計が描画ごとに進めているか(再生している)、進めていないか(止まっている)の区別のことである。既定(`Default`)は、止まっている。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum 再生の状態 {
    #[default]
    止まっている,
    再生している,
}

impl M不変Data for 再生の状態 {}
impl MValueObject for 再生の状態 {}
