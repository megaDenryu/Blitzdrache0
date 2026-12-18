//! @explain @contract 透視投影の量と平行投影の量を作るときの失敗。破れうる前提を選択肢で数え上げ、どの量が値域を外れたかを型で言う。
//!
//! 注意: blitz_mathはglamのみに依存する決まりのためthiserrorを使わず`std::error::Error`を手動実装する。様式は`方向の生成error.rs`に倣う。

use std::fmt;

/// @explain 射影の量の不変条件のどれが破れたか。`量の名前`は値域を外れた量を指す。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 射影の量の生成Error {
    値域外 { 量の名前: &'static str, 値: f32 },
    近と遠の順序が逆 { 近クリップ: f32, 遠クリップ: f32 },
}

impl fmt::Display for 射影の量の生成Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::値域外 { 量の名前, 値 } => write!(f, "射影の量の{量の名前}が値域を外れた: {値}"),
            Self::近と遠の順序が逆 { 近クリップ, 遠クリップ } => write!(f, "射影の量の遠クリップ{遠クリップ}が近クリップ{近クリップ}より手前にある"),
        }
    }
}

impl std::error::Error for 射影の量の生成Error {}
