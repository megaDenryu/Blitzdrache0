//! @explain 姿を集める条件。

use super::基準の長さ;

/// @explain @contract 姿を集める条件とは、姿を集める時刻・基準の揺れ・基準の長さのことである。1回の集めのあいだ、どの茎にも同じ値を渡す。
#[derive(Debug, Clone, Copy)]
pub(super) struct 姿を集める条件 {
    pub(super) 時刻: f64,
    pub(super) 基準の揺れ: f64,
    pub(super) 基準: 基準の長さ,
}
