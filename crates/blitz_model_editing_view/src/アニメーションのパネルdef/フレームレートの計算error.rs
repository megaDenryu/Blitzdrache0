//! @explain フレームレートの計算Error: 入力されたフレームレートの文字列を、格子のフレームレートにできないエラー。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::格子のフレームレートの生成Error;

/// @proof フレームレートの計算Errorとは、入力された文字列を、格子のフレームレート(0より大きい整数の、1秒あたりのフレーム数)にできないエラーのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(super) enum フレームレートの計算Error {
    /// @explain 正の整数として読めない。
    #[error("1秒あたりのフレーム数を整数で入力してください")]
    整数でない,
    /// @explain 読めた整数を、格子のフレームレートにできない(0)。
    #[error(transparent)]
    フレームレートにできない(#[from] 格子のフレームレートの生成Error),
}

impl M不変Data for フレームレートの計算Error {}
impl MValueObject for フレームレートの計算Error {}
