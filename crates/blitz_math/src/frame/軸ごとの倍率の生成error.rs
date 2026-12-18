//! @explain @contract 軸ごとの倍率の生成が返す失敗型。
//!
//! 注意: blitz_mathはglamのみに依存する決まりのため thiserror を使わず`std::error::Error`を手動実装する。様式は`方向の生成error.rs`に倣う。

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 軸ごとの倍率の生成Error {
    非有限の成分 { 添字: usize },
}

impl fmt::Display for 軸ごとの倍率の生成Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::非有限の成分 { 添字 } => write!(f, "軸ごとの倍率の{添字}番目の成分が非有限である"),
        }
    }
}

impl std::error::Error for 軸ごとの倍率の生成Error {}
