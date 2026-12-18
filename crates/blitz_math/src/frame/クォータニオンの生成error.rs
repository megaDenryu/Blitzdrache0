//! @contract @purpose クォータニオン生成の失敗。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! 注意: blitz_mathはglamのみに依存する決まり(数学DDD最小セットの外部依存最小化)のため
//! thiserrorを使わず`std::error::Error`を手動実装する。
//!
//! `非有限成分`は、4成分のどれかが非数か無限大である状態である。非数は正規化しても非数のままであり、受理すると演算の全体へ広がる。
//! `軸の組が右手系でない`は、3軸の組が右手系をなしていない状態である。左手系(鏡像)は回転では重ねられない。

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum クォータニオンの生成Error {
    非有限成分 { x: f32, y: f32, z: f32, w: f32 },
    長さがゼロ,
    単位長でない { 長さ: f32 },
    軸の組が右手系でない { 行列式: f32 },
}

impl fmt::Display for クォータニオンの生成Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::非有限成分 { x, y, z, w } => {
                write!(f, "回転を表すクォータニオンの成分が有限値でない(指定値: ({x}, {y}, {z}, {w}))")
            }
            Self::長さがゼロ => write!(f, "回転を表すクォータニオンの長さがゼロに近い"),
            Self::単位長でない { 長さ } => write!(f, "回転を表すクォータニオンの長さが1でない(長さ{長さ})"),
            Self::軸の組が右手系でない { 行列式 } => {
                write!(f, "3軸の組が右手系でない(行列式{行列式}。右手系なら1になる)")
            }
        }
    }
}

impl std::error::Error for クォータニオンの生成Error {}
