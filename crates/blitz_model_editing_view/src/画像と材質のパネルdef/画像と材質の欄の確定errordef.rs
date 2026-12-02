//! 画像と材質の欄の確定Error: 利用者が画像と材質のパネルの欄で確定した値を、コアの値(画像の名前・画像の寸法・材質の名前・線形の色・材質の係数・色の成分)にできない理由。
//! 理由は、利用者へ見せる日本語の文であり、層6がお知らせ欄の失敗のお知らせにする(`ファイルを映すパネルが求める操作::入力の拒否`)。コアの値を作る関数が受け付けなかった理由は、その関数の文を持つ。名前の失敗は、どの名前かを文の頭に付ける。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_math::単位変換Error;
use blitz_model_editing_core::{利用者が付ける名前の生成Error, 材質の係数の生成Error, 画像の寸法の生成Error, 線形の色の生成Error};

/// 画像と材質の欄の確定Errorとは、利用者が欄で確定した値を、コアの値にできない理由のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum 画像と材質の欄の確定Error {
    /// 欄の値の種類が、その欄に合わない。欄の記述と確定した値の変換が同じ欄から作られているため、起きるのは配線の誤りである。
    値の種類が合わない {
        /// その欄が受け付ける値の種類。
        期待する種類: &'static str,
    },
    /// コアの値を作る関数が、値を受け付けなかった。
    値を使えない {
        /// 受け付けなかった理由の文。
        理由: String,
    },
}

impl M不変Data for 画像と材質の欄の確定Error {}
impl MValueObject for 画像と材質の欄の確定Error {}

impl fmt::Display for 画像と材質の欄の確定Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::値の種類が合わない { 期待する種類 } => write!(f, "受け取った値の種類が{期待する種類}の欄に合わない"),
            Self::値を使えない { 理由 } => write!(f, "{理由}"),
        }
    }
}

impl 画像と材質の欄の確定Error {
    /// 色の成分が0以上255以下の整数でない。
    pub(crate) fn 色の成分が範囲の外() -> Self {
        Self::値を使えない {
            理由: "色の成分は0以上255以下の整数にしてください".to_owned(),
        }
    }

    /// 画像の名前が使えない。理由の頭に、画像の名前の失敗であることを付ける。
    pub(crate) fn from画像の名前の生成error(エラー: 利用者が付ける名前の生成Error) -> Self {
        Self::値を使えない {
            理由: format!("画像の名前が使えない: {エラー}"),
        }
    }

    /// 材質の名前が使えない。理由の頭に、材質の名前の失敗であることを付ける。
    pub(crate) fn from材質の名前の生成error(エラー: 利用者が付ける名前の生成Error) -> Self {
        Self::値を使えない {
            理由: format!("材質の名前が使えない: {エラー}"),
        }
    }

    /// 画像の寸法の幅か高さが整数でない。
    pub(crate) fn 寸法が整数でない() -> Self {
        Self::値を使えない {
            理由: "画素の数は整数にしてください".to_owned(),
        }
    }
}

impl From<画像の寸法の生成Error> for 画像と材質の欄の確定Error {
    fn from(エラー: 画像の寸法の生成Error) -> Self {
        Self::値を使えない { 理由: エラー.to_string() }
    }
}

impl From<線形の色の生成Error> for 画像と材質の欄の確定Error {
    fn from(エラー: 線形の色の生成Error) -> Self {
        Self::値を使えない { 理由: エラー.to_string() }
    }
}

impl From<材質の係数の生成Error> for 画像と材質の欄の確定Error {
    fn from(エラー: 材質の係数の生成Error) -> Self {
        Self::値を使えない { 理由: エラー.to_string() }
    }
}

impl From<単位変換Error> for 画像と材質の欄の確定Error {
    fn from(エラー: 単位変換Error) -> Self {
        Self::値を使えない { 理由: エラー.to_string() }
    }
}
