//! @explain 面取りの角の網の三角形の向きの保存の形。上向きと下向きの名前で持つ。

use serde::{Deserialize, Serialize};

use crate::面取りの角の網の三角形の向き;

#[derive(Serialize, Deserialize)]
pub(crate) enum 面取りの角の網の三角形の向き素データ {
    上向き,
    下向き,
}

impl 面取りの角の網の三角形の向き素データ {
    pub(crate) fn from面取りの角の網の三角形の向き(向き: 面取りの角の網の三角形の向き) -> Self {
        match 向き {
            面取りの角の網の三角形の向き::上向き => Self::上向き,
            面取りの角の網の三角形の向き::下向き => Self::下向き,
        }
    }

    pub(crate) fn to面取りの角の網の三角形の向き(&self) -> 面取りの角の網の三角形の向き {
        match self {
            Self::上向き => 面取りの角の網の三角形の向き::上向き,
            Self::下向き => 面取りの角の網の三角形の向き::下向き,
        }
    }
}
