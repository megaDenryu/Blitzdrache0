//! 変える手の素データKind: 動機の変える手の種類を、ブラウザと取り交わす通信の形。表示用の素データとコマンドの素データの両方が使う。

use blitz_person_editing_core::変える手Kind;
use serde::{Deserialize, Serialize};

/// 変える手の素データKindとは、動機の変える手の3つの種類を、ブラウザと取り交わす通信の形のことである。値の文字はファイルに書く手の名前と同じである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum 変える手の素データKind {
    /// 核の言い回しを変える。
    言い回しを変える,
    /// 核だけを残し、ほかを抜く。
    核だけ残す,
    /// 核を別の場所や人に渡す。
    別の場所や人に渡す,
}

impl 変える手の素データKind {
    pub(crate) fn from変える手Kind(種類: 変える手Kind) -> Self {
        match 種類 {
            変える手Kind::言い回しを変える => Self::言い回しを変える,
            変える手Kind::核だけ残す => Self::核だけ残す,
            変える手Kind::別の場所や人に渡す => Self::別の場所や人に渡す,
        }
    }

    pub(crate) fn into変える手Kind(self) -> 変える手Kind {
        match self {
            Self::言い回しを変える => 変える手Kind::言い回しを変える,
            Self::核だけ残す => 変える手Kind::核だけ残す,
            Self::別の場所や人に渡す => 変える手Kind::別の場所や人に渡す,
        }
    }
}
