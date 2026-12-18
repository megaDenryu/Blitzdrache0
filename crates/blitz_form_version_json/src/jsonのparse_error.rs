//! @explain @purpose JSONのparseError: JSON を読めなかったことを表す値。
//!
//! 利用者へ見せる文(Display)は日本語で、エラーの種類と、分かるときは行と文字の位置だけを含める。serde_json が返す英語の文は、詳しい内容として持つ。英語の文は、この値を作るときに警告のログへ1行書くので、これを使う側のエラー型と画面は、Display の結果だけを表示すればよい。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use serde_json::error::Category;

use crate::jsonの位置def::JSONの位置;

/// @explain JSONのparseErrorとは、JSON のバイト列や JSON の値を、読もうとした形として読めなかった理由のことである。種類は、書き方が間違っている・途中で終わっている・項目や値の種類が合わない・読む途中で入出力に失敗した、の4つに分かれる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JSONのparseError {
    種類: Category,
    位置: Option<JSONの位置>,
    詳しい内容: String,
}

impl M不変Data for JSONのparseError {}
impl MValueObject for JSONのparseError {}

impl JSONのparseError {
    /// @explain serde_json が返したエラーと、読もうとしたバイト列から作る。作るときに、英語の詳しい内容を警告のログへ1行書く。
    pub(crate) fn from理由と入力(理由: serde_json::Error, 入力: &[u8]) -> Self {
        Self::from種類と位置と詳しい内容(理由.classify(), JSONの位置::from理由と入力(&理由, 入力), 理由.to_string())
    }

    /// @explain serde_json が返したエラーだけから作る。JSON の値から読んだ場合は行と列の情報を持たないため、位置なしで作る。
    pub(crate) fn from理由(理由: serde_json::Error) -> Self {
        Self::from理由と入力(理由, &[])
    }

    fn from種類と位置と詳しい内容(種類: Category, 位置: Option<JSONの位置>, 詳しい内容: String) -> Self {
        let 値 = Self { 種類, 位置, 詳しい内容 };
        log::warn!("[blitz_form_version_json] {値}: {}", 値.詳しい内容);
        値
    }

    fn 種類の説明(&self) -> &'static str {
        match self.種類 {
            Category::Syntax => "JSON の書き方が間違っている",
            Category::Eof => "JSON が途中で終わっている",
            Category::Data => "JSON の項目や値の種類が、読み込みに必要なものと合わない",
            Category::Io => "JSON を読む途中で入出力に失敗した",
        }
    }
}

impl fmt::Display for JSONのparseError {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "{}", self.種類の説明())?;
        match self.位置 {
            Some(位置) => write!(書き先, "({位置})"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for JSONのparseError {}
