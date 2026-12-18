//! @explain 書き換える区画Mapの生成Error: 渡した表が、書き換える区画Mapとして使えない理由。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 書き換える区画Mapの生成Error {
    /// @contract @purpose 表が空である。区画を1つも変えないブラシの操作では、このコマンドを作らない。
    #[error("書き換える区画が1つも無い")]
    空である,
}

impl M不変Data for 書き換える区画Mapの生成Error {}
impl MValueObject for 書き換える区画Mapの生成Error {}
