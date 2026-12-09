//! 台詞の識別子の parseError: 16桁の16進数の文字列を台詞の識別子として読めなかった失敗。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

/// 台詞の識別子のparseErrorとは、文字列が、16桁の小文字の16進数でなかった失敗のことである。大文字の16進数も断る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 台詞の識別子のparseError {
    /// 文字の数が16でなかった。
    桁の数が違う {
        /// 文字列の文字の数。
        桁の数: usize,
    },
    /// 0から9とaからfの小文字のどれでもない文字があった。
    小文字の16進数でない文字 {
        /// 最初に見つかった、その文字。
        文字: char,
    },
}

impl M不変Data for 台詞の識別子のparseError {}
impl MValueObject for 台詞の識別子のparseError {}

impl fmt::Display for 台詞の識別子のparseError {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::桁の数が違う { 桁の数 } => write!(書き先, "台詞の識別子は16桁の小文字の16進数で書く。この文字列は{桁の数}桁ある"),
            Self::小文字の16進数でない文字 { 文字 } => write!(書き先, "台詞の識別子に、小文字の16進数でない文字 {文字:?} がある。0から9とaからfの小文字だけを受け取る"),
        }
    }
}

impl std::error::Error for 台詞の識別子のparseError {}
