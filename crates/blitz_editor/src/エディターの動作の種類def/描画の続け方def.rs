//! @explain @purpose 描画の続け方: エディターの動作の種類が答える、次の描画の時期を再描画の予定の描く理由で決めるか、開発用の起動が描き終えるまで描き続けるかの区別。
//!
//! 開発用の起動は描画の間隔を測らないため、直ちに描き続けて早く終える。

use std::time::Instant;

use blitz_design::{MValueObject, M不変Data};

use crate::再描画の予定def::{再描画の予定, 次の描画の時期Result};

/// @explain 描画の続け方とは、描く理由に従うか、直ちに描き続けるかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 描画の続け方 {
    描く理由に従う,
    直ちに描き続ける,
}

impl M不変Data for 描画の続け方 {}
impl MValueObject for 描画の続け方 {}

impl 描画の続け方 {
    /// @explain この続け方で、再描画の予定から次の描画の時期を決める。描く理由に従うなら予定の答えのままであり、描き続けるなら描く理由を問わず描く。
    pub(crate) fn 次の描画の時期を判定する(self, 予定: &再描画の予定, 今: Instant) -> 次の描画の時期Result {
        match self {
            Self::描く理由に従う => 予定.次の描画の時期(今),
            Self::直ちに描き続ける => 次の描画の時期Result::直ちに,
        }
    }
}
