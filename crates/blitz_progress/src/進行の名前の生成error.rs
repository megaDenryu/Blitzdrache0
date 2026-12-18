//! @explain 章の名前と時間帯の名前を作れなかったときの失敗。

use blitz_design::{MValueObject, M不変Data};

/// @explain 進行の名前の生成Errorとは、章の名前か時間帯の名前を、決まりに合わない文字列から作ろうとした失敗のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 進行の名前の生成Error {
    #[error("空か空白だけの名前は使えない")]
    空か空白だけである,
}

impl M不変Data for 進行の名前の生成Error {}
impl MValueObject for 進行の名前の生成Error {}
