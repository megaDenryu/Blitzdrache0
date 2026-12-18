//! @explain 再生位置が飛び移る理由。理由によって、飛び越えるシグナルと丸ごと越えたクリップの扱いが変わる。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 飛び移る理由 {
    /// @explain 利用者が再生位置のつまみを動かした。飛び越えるシグナルは起こさず、丸ごと越えたクリップの呼び出しも呼ばない。
    つまみを動かす,
    /// @explain @contract 演出を飛ばした。シグナルの種類が演出を飛ばしたときに起こすと答えたシグナルだけを起こし、丸ごと越えたクリップには入った・写す・出たを呼ぶ。
    演出を飛ばす,
}

impl M不変Data for 飛び移る理由 {}
impl MValueObject for 飛び移る理由 {}
