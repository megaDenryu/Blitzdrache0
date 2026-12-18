//! @explain 止まった所の確認Error: 出現の木に止まった所があり、止まった所の無い出現の木にできない理由。

use blitz_design::{MValueObject, M不変Data};
use thiserror::Error;

use super::出現の止まった所def::出現の止まった所;

/// @proof 止まった所の確認Errorとは、出現の木に止まった出現(道の上にある参照先・表に無い参照先・たどるノードの数の上限)があるので、止まった所の無い出現の木にできないことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("出現の木が{0:?}で止まった")]
pub struct 止まった所の確認Error(出現の止まった所);

impl M不変Data for 止まった所の確認Error {}
impl MValueObject for 止まった所の確認Error {}

impl 止まった所の確認Error {
    // @explain @contract 止まった所から作る。作るのは止まった所の無い出現の木だけである。
    pub(super) const fn from止まった所(止まった所: 出現の止まった所) -> Self {
        Self(止まった所)
    }

    pub const fn 止まった所(&self) -> 出現の止まった所 {
        self.0
    }
}
