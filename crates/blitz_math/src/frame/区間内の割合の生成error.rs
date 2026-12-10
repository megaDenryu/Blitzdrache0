//! 区間内の割合を作るときの失敗。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! 注意: blitz_mathはglamのみに依存する決まりのためthiserrorを使わず`std::error::Error`を手動実装する。様式は`射影の量の生成error.rs`に倣う。

use std::fmt;

/// 区間内の割合の不変条件のどれが破れたか。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 区間内の割合の生成Error {
    非有限値 { 値: f32 },
    範囲外 { 値: f32 },
}

impl fmt::Display for 区間内の割合の生成Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::非有限値 { 値 } => write!(f, "区間内の割合が有限値でない(指定値: {値})"),
            Self::範囲外 { 値 } => write!(f, "区間内の割合が0以上1以下でない(指定値: {値})"),
        }
    }
}

impl std::error::Error for 区間内の割合の生成Error {}
