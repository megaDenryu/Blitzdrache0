//! @explain 人物のフォルダーを読めなかった失敗。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::人物のフォルダーの問題;

/// @explain @contract 人物のフォルダーのreadErrorとは、人物のフォルダーを読んだときに見つかった問題を全部並べた失敗のことである。1つ以上の問題を持つ。表示は問題を1行ずつ並べる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 人物のフォルダーのreadError {
    問題list: Vec<人物のフォルダーの問題>,
}

impl M不変Data for 人物のフォルダーのreadError {}
impl MValueObject for 人物のフォルダーのreadError {}

impl 人物のフォルダーのreadError {
    // @contract 問題が1つ以上あることは、呼ぶ側が確認済みである。
    pub(crate) fn new(問題list: Vec<人物のフォルダーの問題>) -> Self {
        Self { 問題list }
    }

    /// @explain 見つかった問題の一覧。見つかった順である。
    pub fn 問題list(&self) -> &[人物のフォルダーの問題] {
        &self.問題list
    }
}

impl fmt::Display for 人物のフォルダーのreadError {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "人物のフォルダーを読めない({}件の問題)", self.問題list.len())?;
        for 問題 in &self.問題list {
            write!(書き先, "\n{問題}")?;
        }
        Ok(())
    }
}

impl std::error::Error for 人物のフォルダーのreadError {}
