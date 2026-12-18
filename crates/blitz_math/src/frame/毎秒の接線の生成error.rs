//! @explain @contract 毎秒の接線を作るときの失敗。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! 注意: blitz_mathはglamのみに依存する決まりのためthiserrorを使わず`std::error::Error`を手動実装する。様式は`クォータニオンの生成error.rs`に倣う。

use std::fmt;

/// @explain 毎秒の接線の不変条件のどれが破れたか。`間の時間が正でない`は、回転の成分の差を時間で割って作るときの割る側が0以下だった状態である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 毎秒の接線の生成Error {
    非有限成分 { x: f32, y: f32, z: f32, w: f32 },
    間の時間が正でない { 秒: f32 },
}

impl fmt::Display for 毎秒の接線の生成Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::非有限成分 { x, y, z, w } => write!(f, "毎秒の接線の成分が有限値でない(指定値: ({x}, {y}, {z}, {w}))"),
            Self::間の時間が正でない { 秒 } => write!(f, "毎秒の接線を計算する間の時間が0より大きくない(指定値: {秒}秒)"),
        }
    }
}

impl std::error::Error for 毎秒の接線の生成Error {}
