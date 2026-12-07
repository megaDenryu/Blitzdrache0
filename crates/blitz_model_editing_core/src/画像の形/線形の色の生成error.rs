//! 線形の色の生成Error: 渡した3成分が、線形の色として使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// 線形の色の生成Errorとは、渡した赤・緑・青の3成分が、線形の色として使えない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 線形の色の生成Error {
    /// どれかの成分が、0以上1以下の有限値でない。
    #[error("線形の色の成分(赤・緑・青の順に{成分:?})は、どれも0以上1以下の有限値でなければならない")]
    成分が範囲の外 {
        /// 渡した赤・緑・青の順の3成分。
        成分: [f32; 3],
    },
}

impl M不変Data for 線形の色の生成Error {}
impl MValueObject for 線形の色の生成Error {}
