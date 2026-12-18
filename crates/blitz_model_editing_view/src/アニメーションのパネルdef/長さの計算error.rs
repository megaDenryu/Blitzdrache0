//! @explain 長さの計算Error: 入力された長さの文字列を、アニメーションクリップの長さにできないエラー。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::アニメーションクリップの長さの生成Error;

use super::秒の文字列のparse_error::秒の文字列のparseError;

/// @explain 長さの計算Errorとは、入力された秒の文字列を、アニメーションクリップの長さ(0より大きい時間差)にできないエラーのことである。文字列を秒として読めないか、読めた時間差が長さにできないかのどちらかである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(super) enum 長さの計算Error {
    #[error(transparent)]
    秒の文字列を読めない(#[from] 秒の文字列のparseError),
    /// @explain 読めた時間差を、アニメーションクリップの長さにできない(0以下)。
    #[error(transparent)]
    長さにできない(#[from] アニメーションクリップの長さの生成Error),
}

impl M不変Data for 長さの計算Error {}
impl MValueObject for 長さの計算Error {}
