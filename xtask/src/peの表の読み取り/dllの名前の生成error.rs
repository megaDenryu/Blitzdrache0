//! DLLの名前の生成Error: 文字列から、DLLの名前を作れなかった理由。

use std::fmt;

/// DLLの名前を作れなかった理由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DLLの名前の生成Error {
    /// 文字列に、ASCIIでない文字がある。
    ASCIIでない {
        /// 受け取った文字列。
        文字列: String,
    },
}

impl fmt::Display for DLLの名前の生成Error {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ASCIIでない { 文字列 } => write!(書き手, "DLLの名前にASCIIでない文字がある: {文字列:?}"),
        }
    }
}

impl std::error::Error for DLLの名前の生成Error {}
