//! @explain @contract 画像と材質の欄の確定Error: 利用者が画像と材質のパネルの欄で確定した値を、コアの値(画像の名前・画像の寸法・材質の名前・線形の色・材質の係数・色の成分)にできない理由。
//! 理由は、層6がお知らせ欄の失敗のお知らせにする(`ファイルを映すパネルが求める操作::入力の拒否`)。画面に出す文は `画面に出す理由` の実装が持ち、`Display` の文はログと詳しい内容のための文である。コアの値を作る関数が受け付けなかった理由は、その関数の誤りを持つ。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_math::単位変換Error;
use blitz_model_editing_core::{利用者が付ける名前の生成Error, 材質の係数の生成Error, 画像の寸法の生成Error, 線形の色の生成Error};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum 画像と材質の欄の確定Error {
    /// @contract 欄の値の種類が、その欄に合わない。欄の記述と確定した値の変換が同じ欄から作られているため、起きるのは配線の誤りである。
    値の種類が合わない {
        期待する種類: &'static str,
    },
    /// @explain 色の成分が0以上255以下の整数でない。
    色の成分が範囲の外,
    寸法が整数でない,
    画像の名前が使えない(利用者が付ける名前の生成Error),
    材質の名前が使えない(利用者が付ける名前の生成Error),
    画像の寸法にできない(画像の寸法の生成Error),
    線形の色にできない(線形の色の生成Error),
    材質の係数にできない(材質の係数の生成Error),
    /// @explain 単位の変換が値を受け付けなかった。
    値を使えない {
        /// @explain 受け付けなかった理由の文。ログと詳しい内容のための文である。
        理由: 単位変換Error,
    },
}

impl M不変Data for 画像と材質の欄の確定Error {}
impl MValueObject for 画像と材質の欄の確定Error {}

impl fmt::Display for 画像と材質の欄の確定Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::値の種類が合わない { 期待する種類 } => write!(f, "受け取った値の種類が{期待する種類}の欄に合わない"),
            Self::色の成分が範囲の外 => write!(f, "色の成分は0以上255以下の整数にしてください"),
            Self::寸法が整数でない => write!(f, "画素の数は整数にしてください"),
            Self::画像の名前が使えない(エラー) => write!(f, "画像の名前が使えない: {エラー}"),
            Self::材質の名前が使えない(エラー) => write!(f, "材質の名前が使えない: {エラー}"),
            Self::画像の寸法にできない(エラー) => write!(f, "{エラー}"),
            Self::線形の色にできない(エラー) => write!(f, "{エラー}"),
            Self::材質の係数にできない(エラー) => write!(f, "{エラー}"),
            Self::値を使えない { 理由 } => write!(f, "{理由}"),
        }
    }
}

impl 画像と材質の欄の確定Error {
    pub(crate) fn from画像の名前の生成error(エラー: 利用者が付ける名前の生成Error) -> Self {
        Self::画像の名前が使えない(エラー)
    }

    pub(crate) fn from材質の名前の生成error(エラー: 利用者が付ける名前の生成Error) -> Self {
        Self::材質の名前が使えない(エラー)
    }
}

impl From<画像の寸法の生成Error> for 画像と材質の欄の確定Error {
    fn from(エラー: 画像の寸法の生成Error) -> Self {
        Self::画像の寸法にできない(エラー)
    }
}

impl From<線形の色の生成Error> for 画像と材質の欄の確定Error {
    fn from(エラー: 線形の色の生成Error) -> Self {
        Self::線形の色にできない(エラー)
    }
}

impl From<材質の係数の生成Error> for 画像と材質の欄の確定Error {
    fn from(エラー: 材質の係数の生成Error) -> Self {
        Self::材質の係数にできない(エラー)
    }
}

impl From<単位変換Error> for 画像と材質の欄の確定Error {
    fn from(エラー: 単位変換Error) -> Self {
        Self::値を使えない { 理由: エラー }
    }
}
