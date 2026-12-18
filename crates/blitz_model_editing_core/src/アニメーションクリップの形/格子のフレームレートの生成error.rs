//! @explain 格子のフレームレートの生成Error: 渡したフレーム数を、格子のフレームレートにできない理由。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 格子のフレームレートの生成Errorとは、渡した1秒あたりのフレーム数を、格子のフレームレート(0より大きい整数)にできない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 格子のフレームレートの生成Error {
    #[error("格子のフレームレートは0より大きくなければならない")]
    フレーム数が0である,
}

impl M不変Data for 格子のフレームレートの生成Error {}
impl MValueObject for 格子のフレームレートの生成Error {}
