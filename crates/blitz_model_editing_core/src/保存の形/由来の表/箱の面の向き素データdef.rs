//! @explain 箱の面の向きの保存の形。6つの向きの名前で持つ。

use serde::{Deserialize, Serialize};

use crate::箱の面の向き;

#[derive(Serialize, Deserialize)]
pub(crate) enum 箱の面の向き素データ {
    Xの正,
    Xの負,
    Yの正,
    Yの負,
    Zの正,
    Zの負,
}

impl 箱の面の向き素データ {
    pub(crate) fn from箱の面の向き(向き: 箱の面の向き) -> Self {
        match 向き {
            箱の面の向き::Xの正 => Self::Xの正,
            箱の面の向き::Xの負 => Self::Xの負,
            箱の面の向き::Yの正 => Self::Yの正,
            箱の面の向き::Yの負 => Self::Yの負,
            箱の面の向き::Zの正 => Self::Zの正,
            箱の面の向き::Zの負 => Self::Zの負,
        }
    }

    pub(crate) fn to箱の面の向き(&self) -> 箱の面の向き {
        match self {
            Self::Xの正 => 箱の面の向き::Xの正,
            Self::Xの負 => 箱の面の向き::Xの負,
            Self::Yの正 => 箱の面の向き::Yの正,
            Self::Yの負 => 箱の面の向き::Yの負,
            Self::Zの正 => 箱の面の向き::Zの正,
            Self::Zの負 => 箱の面の向き::Zの負,
        }
    }
}
