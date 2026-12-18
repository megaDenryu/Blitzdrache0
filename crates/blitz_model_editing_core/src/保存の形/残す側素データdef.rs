//! @explain 残す側の保存の形。正の側と負の側の名前で持つ。

use serde::{Deserialize, Serialize};

use crate::残す側;

#[derive(Serialize, Deserialize)]
pub(super) enum 残す側素データ {
    正の側,
    負の側,
}

impl 残す側素データ {
    pub(super) fn from残す側(側: 残す側) -> Self {
        match 側 {
            残す側::正の側 => Self::正の側,
            残す側::負の側 => Self::負の側,
        }
    }

    pub(super) fn to残す側(&self) -> 残す側 {
        match self {
            Self::正の側 => 残す側::正の側,
            Self::負の側 => 残す側::負の側,
        }
    }
}
