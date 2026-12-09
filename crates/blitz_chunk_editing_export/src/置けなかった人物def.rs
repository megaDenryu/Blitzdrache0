//! 置けなかった人物: 実行時の名簿へ変換できなかった人物の識別子と、その理由。

use std::fmt;

use blitz_person_editing_core::人物の識別子;

use crate::人物の変換Error;

/// 置けなかった人物とは、実行時の名簿へ変換できなかった人物の識別子と、変換できなかった理由の組のことである。
#[derive(Debug)]
pub struct 置けなかった人物 {
    識別子: 人物の識別子,
    理由: 人物の変換Error,
}

impl 置けなかった人物 {
    pub(crate) fn new(識別子: 人物の識別子, 理由: 人物の変換Error) -> Self {
        Self { 識別子, 理由 }
    }

    /// 置けなかった人物の識別子。
    pub fn 識別子(&self) -> &人物の識別子 {
        &self.識別子
    }

    /// 置けなかった理由。
    pub fn 理由(&self) -> &人物の変換Error {
        &self.理由
    }
}

impl fmt::Display for 置けなかった人物 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "人物 {}: {}", self.識別子.文字列(), self.理由)
    }
}
