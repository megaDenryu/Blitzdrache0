//! 単位の量を `try_new` で作るときの失敗。単精度の型も、拒んだ値を倍精度へ広げて持つ。

use std::fmt;

/// 単位の量の生成が拒んだ入力。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 単位の量の生成Error {
    /// 入力が有限値でない(非数・無限大)。
    非有限値 { 値: f64 },
}

impl fmt::Display for 単位の量の生成Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::非有限値 { 値 } => write!(formatter, "単位の量の値{値}が有限値でない"),
        }
    }
}

impl std::error::Error for 単位の量の生成Error {}
