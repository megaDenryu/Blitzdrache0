//! @contract 区間の式で回転を計算するときの失敗。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! 注意: blitz_mathはglamのみに依存する決まりのためthiserrorを使わず`std::error::Error`を手動実装する。様式は`クォータニオンの生成error.rs`に倣う。

use std::fmt;

/// @contract 区間の式の計算の前提のどれが破れたか。`エルミート補間の結果を単位化できない`は、補間で計算した4成分の長さの2乗が0に近いか有限でなく、長さ1へそろえられなかった状態である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 区間の式の計算Error {
    区間の長さが正でない { 秒: f32 },
    エルミート補間の結果を単位化できない { 長さの2乗: f32 },
}

impl fmt::Display for 区間の式の計算Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::区間の長さが正でない { 秒 } => write!(f, "区間の長さが0より大きくない(指定値: {秒}秒)"),
            Self::エルミート補間の結果を単位化できない { 長さの2乗 } => write!(f, "エルミート補間で計算した4成分の長さの2乗が0に近いか有限でない(長さの2乗: {長さの2乗})"),
        }
    }
}

impl std::error::Error for 区間の式の計算Error {}
