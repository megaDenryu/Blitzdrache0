//! @contract 位置と大きさの毎秒の接線を作るときの失敗。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! 注意: blitz_mathはglamのみに依存する決まりのためthiserrorを使わず`std::error::Error`を手動実装する。様式は`軸ごとの倍率の生成error.rs`に倣う。

use std::fmt;

/// @explain 3成分の毎秒の接線の不変条件のどれが破れたか。`非有限成分`は、x・y・zの順で数えた添字の成分が非数か無限大だった状態である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 三成分の接線の生成Error {
    非有限成分 { 添字: usize },
}

impl fmt::Display for 三成分の接線の生成Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::非有限成分 { 添字 } => write!(f, "毎秒の接線の{添字}番目の成分が有限値でない"),
        }
    }
}

impl std::error::Error for 三成分の接線の生成Error {}
