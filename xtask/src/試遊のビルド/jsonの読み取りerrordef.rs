//! jsonの読み取りError: cargo が標準出力へ出す1行のJSONを、値に読めなかった理由。位置は行の先頭からの字の数である。

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct jsonの読み取りError {
    位置: usize,
    事由: &'static str,
}

impl jsonの読み取りError {
    pub(super) fn new(位置: usize, 事由: &'static str) -> Self {
        Self { 位置, 事由 }
    }
}

impl std::error::Error for jsonの読み取りError {}

impl fmt::Display for jsonの読み取りError {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き手, "JSONの{}字目: {}", self.位置, self.事由)
    }
}
