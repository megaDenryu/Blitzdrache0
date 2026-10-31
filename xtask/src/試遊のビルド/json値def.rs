//! json値: cargo が標準出力へ出す1行のJSONを読んだ値。xtask は外部のクレートへ依存しないため、必要な形(オブジェクト・配列・文字列・数・真偽・null)だけを小さく読む。
//!
//! 数と真偽は、cargo の出力から読みたい項目に出てこないため、値を持たずに種類だけを持つ。

use super::json読み手def::json読み手;
use super::jsonの読み取りerrordef::jsonの読み取りError;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct json項目 {
    名前: String,
    値: json値,
}

impl json項目 {
    pub(super) fn new(名前: String, 値: json値) -> Self {
        Self { 名前, 値 }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum json値 {
    空,
    真偽,
    数,
    文字列(String),
    配列(Vec<json値>),
    対象(Vec<json項目>),
}

impl json値 {
    /// 1行のJSONを読む。値の後ろに字が残っていれば断る。
    pub(super) fn try_parse表記(表記: &str) -> Result<Self, jsonの読み取りError> {
        json読み手::new(表記).try_全体を読む()
    }

    /// 対象の項目を名前で探す。対象でなければ、または項目が無ければ None である。
    pub(super) fn find項目(&self, 名前: &str) -> Option<&json値> {
        match self {
            Self::対象(項目list) => 項目list.iter().find(|項目| 項目.名前 == 名前).map(|項目| &項目.値),
            _ => None,
        }
    }

    /// 文字列なら中身を返す。
    pub(super) fn as文字列(&self) -> Option<&str> {
        match self {
            Self::文字列(中身) => Some(中身),
            _ => None,
        }
    }

    /// 配列なら要素の並びを返す。
    pub(super) fn as配列(&self) -> Option<&[json値]> {
        match self {
            Self::配列(要素list) => Some(要素list),
            _ => None,
        }
    }
}
