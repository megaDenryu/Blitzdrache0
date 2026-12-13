//! JSONのparseError: JSON の形を読めなかったことを表す値。
//!
//! 利用者へ見せる文(Display)は日本語で、読めなかった種類と、分かるときは行と文字の位置だけを書く。serde_json が返す英語の文は、詳しい内容として持つ。英語の文は、この値を作る所で警告のログへ1行書くので、これを使う側のエラー型と画面は、Display だけを出せばよい。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use serde_json::error::Category;

use crate::jsonの位置def::JSONの位置;

/// JSONのparseErrorとは、JSON のバイト列を、読もうとした形として読めなかった理由のことである。種類は、形が壊れている・途中で終わっている・形は読めたが中身が必要な形として読めない、の別を持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JSONのparseError {
    種類: Category,
    位置: Option<JSONの位置>,
    詳しい内容: String,
}

impl M不変Data for JSONのparseError {}
impl MValueObject for JSONのparseError {}

impl JSONのparseError {
    /// serde_json が返した理由と、読もうとしたバイト列から作る。作るとき、英語の詳しい内容を警告のログへ1行書く。
    pub(crate) fn from理由と入力(理由: serde_json::Error, 入力: &[u8]) -> Self {
        Self::new(理由.classify(), JSONの位置::find理由の位置(&理由, 入力), 理由.to_string())
    }

    /// serde_json が返した理由から作る。JSON の値から読んだ理由は位置を持たないので、位置を持たない値を作る。
    pub(crate) fn from位置を持たない理由(理由: serde_json::Error) -> Self {
        Self::from理由と入力(理由, &[])
    }

    fn new(種類: Category, 位置: Option<JSONの位置>, 詳しい内容: String) -> Self {
        let 値 = Self { 種類, 位置, 詳しい内容 };
        log::warn!("[blitz_form_version_json] {値}: {}", 値.詳しい内容);
        値
    }

    /// serde_json が返した英語の文。利用者へ見せず、ログへ書くために取り出す。
    pub fn 詳しい内容(&self) -> &str {
        &self.詳しい内容
    }

    fn 種類の説明(&self) -> &'static str {
        match self.種類 {
            Category::Syntax => "JSON の形が壊れている",
            Category::Eof => "JSON が途中で終わっている",
            Category::Data => "JSON の形は読めたが、中身が必要な形として読めない",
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
