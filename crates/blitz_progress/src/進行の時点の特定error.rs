//! @explain 名前から進行の時点を特定できなかったときの失敗。

use blitz_design::{MValueObject, M不変Data};

use crate::{時間帯の名前, 章の名前};

/// @explain 進行の時点の特定Errorとは、章の名前と時間帯の名前の組から進行の時点を決めようとして、進行の定義に無い名前があった失敗のことである。無かった名前を全部持つ。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 進行の時点の特定Error {
    #[error("章の名前 {} が進行の定義に無い", .章.文字列())]
    章が無い {
        章: 章の名前,
    },
    #[error("時間帯の名前 {} が進行の定義に無い", .時間帯.文字列())]
    時間帯が無い {
        時間帯: 時間帯の名前,
    },
    #[error("章の名前 {} も時間帯の名前 {} も進行の定義に無い", .章.文字列(), .時間帯.文字列())]
    章も時間帯も無い {
        章: 章の名前,
        時間帯: 時間帯の名前,
    },
}

impl M不変Data for 進行の時点の特定Error {}
impl MValueObject for 進行の時点の特定Error {}
