//! @explain 声のフォルダーを読めなかった失敗。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::声のフォルダーの問題;

/// @proof @contract 声のフォルダーのreadErrorとは、声のフォルダーを読んだときに見つかった問題を全部並べた失敗のことである。1つ以上の問題を持つ。表示は問題を1行ずつ並べる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 声のフォルダーのreadError {
    問題list: Vec<声のフォルダーの問題>,
}

impl M不変Data for 声のフォルダーのreadError {}
impl MValueObject for 声のフォルダーのreadError {}

impl 声のフォルダーのreadError {
    // @contract 問題が1つ以上あることは、呼ぶ側が確認済みである。
    pub(crate) fn from問題list(問題list: Vec<声のフォルダーの問題>) -> Self {
        Self { 問題list }
    }

    /// @explain 見つかった問題のList。パスの昇順である。
    pub fn 問題list(&self) -> &[声のフォルダーの問題] {
        &self.問題list
    }

    /// @explain 見つかった問題が全部、入出力の問題か(`声のフォルダーの問題::入出力の問題か`)。1つでも内容の問題があれば偽を返す。
    pub fn 入出力の問題だけか(&self) -> bool {
        self.問題list.iter().all(声のフォルダーの問題::入出力の問題か)
    }
}

impl fmt::Display for 声のフォルダーのreadError {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "声のフォルダーを読めない({}件の問題)", self.問題list.len())?;
        for 問題 in &self.問題list {
            write!(書き先, "\n{問題}")?;
        }
        Ok(())
    }
}

impl std::error::Error for 声のフォルダーのreadError {}
