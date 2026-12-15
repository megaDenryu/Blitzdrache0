//! ゲームオブジェクトの欄の確定Error: 利用者が木の一覧かインスペクターの欄で確定した値を、コアの値(ゲームオブジェクトの名前・ローカル変換)にできない理由。
//! 理由は、利用者へ見せる日本語の文であり、層6がお知らせ欄の失敗のお知らせにする(`ファイルを映すパネルが求める操作::入力の拒否`)。コアの値を作る関数が受け付けなかった理由は、その関数の文を持つ。名前の失敗は、どの名前かを文の頭に付ける。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::利用者が付ける名前の生成Error;

/// ゲームオブジェクトの欄の確定Errorとは、利用者が欄で確定した値を、コアの値にできない理由のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ゲームオブジェクトの欄の確定Error {
    /// 欄の値の種類が、その欄に合わない。欄の記述と確定した値の変換が同じ欄から作られているため、起きるのは配線の誤りである。
    値の種類が合わない {
        /// その欄が受け付ける値の種類。
        期待する種類: &'static str,
    },
    /// コアの値を作る関数が、値を受け付けなかった。
    値を使えない {
        /// 受け付けなかった理由の文。ログと詳しい内容のための文である。
        理由: String,
    },
    /// 名前が使えない。
    名前が使えない(利用者が付ける名前の生成Error),
}

impl M不変Data for ゲームオブジェクトの欄の確定Error {}
impl MValueObject for ゲームオブジェクトの欄の確定Error {}

impl fmt::Display for ゲームオブジェクトの欄の確定Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::値の種類が合わない { 期待する種類 } => write!(f, "受け取った値の種類が{期待する種類}の欄に合わない"),
            Self::値を使えない { 理由 } => write!(f, "{理由}"),
            Self::名前が使えない(エラー) => write!(f, "名前が使えない: {エラー}"),
        }
    }
}

impl ゲームオブジェクトの欄の確定Error {
    /// コアの値を作る関数が断った理由から作る。理由の文は、その関数の `Display` が持つ。
    pub(crate) fn from断った理由(理由: impl fmt::Display) -> Self {
        Self::値を使えない { 理由: 理由.to_string() }
    }

    /// 名前が使えない。
    pub(crate) fn from名前の生成error(エラー: 利用者が付ける名前の生成Error) -> Self {
        Self::名前が使えない(エラー)
    }
}
