//! 目録に載せる型の宣言の変換Error: derive が書いた宣言を、ゲームの物の型の記述かゲームのコンポーネントの記述へ変えられない理由。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::{型とコンポーネントの記述の生成Error, 欄の値の宣言の変換Error, 欄の値の記述の置き換えError, 欄の名前, 空でない文字列の生成Error};

/// 目録に載せる型の宣言の変換Errorとは、derive が書いた宣言を、ゲームの物の型の記述かゲームのコンポーネントの記述へ変えられない理由のことである。
#[derive(Debug, Clone, PartialEq)]
pub enum 目録に載せる型の宣言の変換Error {
    /// 不変の識別子か名前か欄の名前か旧名が空である。derive は空の文字列を書かないので、手で書いた宣言でだけ起きる。
    名前または識別子が空(空でない文字列の生成Error),
    /// 欄の型が答えた値の宣言が、記述にならない(既定値が有限でない・選択肢の名前が空か重なる・既定値が選べる名前に無い)。
    欄の値の宣言が合わない {
        /// 欄の名前。
        欄: 欄の名前,
        /// 合わない理由。
        理由: 欄の値の宣言の変換Error,
    },
    /// 属性に書いた範囲が、欄の値の種類か、欄の型が答えた既定値に合わない。
    欄の範囲が合わない {
        /// 範囲を書いた欄の名前。
        欄: 欄の名前,
        /// 合わない理由。
        理由: 欄の値の記述の置き換えError,
    },
    /// 欄の名前と旧名の中に、同じ名前が2つある。
    欄の名前が重なる(型とコンポーネントの記述の生成Error),
}

impl M不変Data for 目録に載せる型の宣言の変換Error {}
impl MValueObject for 目録に載せる型の宣言の変換Error {}

impl From<空でない文字列の生成Error> for 目録に載せる型の宣言の変換Error {
    fn from(理由: 空でない文字列の生成Error) -> Self {
        Self::名前または識別子が空(理由)
    }
}

impl From<型とコンポーネントの記述の生成Error> for 目録に載せる型の宣言の変換Error {
    fn from(理由: 型とコンポーネントの記述の生成Error) -> Self {
        Self::欄の名前が重なる(理由)
    }
}

impl fmt::Display for 目録に載せる型の宣言の変換Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::名前または識別子が空(理由) => write!(f, "{理由}"),
            Self::欄の値の宣言が合わない { 欄, 理由 } => write!(f, "欄 {} の型が答えた値の宣言が合わない: {理由}", 欄.as文字列()),
            Self::欄の範囲が合わない { 欄, 理由 } => write!(f, "欄 {} の範囲が合わない: {理由}", 欄.as文字列()),
            Self::欄の名前が重なる(理由) => write!(f, "{理由}"),
        }
    }
}

impl std::error::Error for 目録に載せる型の宣言の変換Error {}
