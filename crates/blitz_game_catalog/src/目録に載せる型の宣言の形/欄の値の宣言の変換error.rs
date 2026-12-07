//! 欄の値の宣言の変換Error: 欄の型が返した欄の値の宣言を、欄の値の記述へ変換できない理由。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::{有限の実数の生成Error, 空でない文字列の生成Error, 選択肢の欄の記述の生成Error};

/// 欄の値の宣言の変換Errorとは、欄の型が返した欄の値の宣言を、欄の値の記述へ変換できない理由のことである。
#[derive(Debug, Clone, PartialEq)]
pub enum 欄の値の宣言の変換Error {
    /// 長さか角度の既定値が有限でない。
    既定値が有限でない(有限の実数の生成Error),
    /// 選択肢の欄の既定値か選べる名前に、空の名前がある。
    選択肢の名前が空(空でない文字列の生成Error),
    /// 選択肢の欄の選べる名前が重なるか、既定値が選べる名前に無い。
    選択肢が合わない(選択肢の欄の記述の生成Error),
}

impl M不変Data for 欄の値の宣言の変換Error {}
impl MValueObject for 欄の値の宣言の変換Error {}

impl From<有限の実数の生成Error> for 欄の値の宣言の変換Error {
    fn from(理由: 有限の実数の生成Error) -> Self {
        Self::既定値が有限でない(理由)
    }
}

impl From<空でない文字列の生成Error> for 欄の値の宣言の変換Error {
    fn from(理由: 空でない文字列の生成Error) -> Self {
        Self::選択肢の名前が空(理由)
    }
}

impl From<選択肢の欄の記述の生成Error> for 欄の値の宣言の変換Error {
    fn from(理由: 選択肢の欄の記述の生成Error) -> Self {
        Self::選択肢が合わない(理由)
    }
}

impl fmt::Display for 欄の値の宣言の変換Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::既定値が有限でない(理由) => write!(f, "既定値: {理由}"),
            Self::選択肢の名前が空(理由) => write!(f, "選択肢の名前: {理由}"),
            Self::選択肢が合わない(理由) => write!(f, "{理由}"),
        }
    }
}

impl std::error::Error for 欄の値の宣言の変換Error {}
