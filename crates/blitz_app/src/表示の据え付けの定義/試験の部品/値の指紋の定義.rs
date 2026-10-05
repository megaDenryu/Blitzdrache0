//! UI描画の試験の値を、FNV-1aの64ビットの指紋へ畳む。浮動小数はビット列を使い、表記の畳み方も既存の基準値と揃える。

use std::fmt;

pub(super) struct 値の指紋(u64);

impl 値の指紋 {
    pub(super) fn 始める() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    pub(super) fn 単精度を足す(self, 値: f32) -> Self {
        self.バイト列を足す(&値.to_bits().to_le_bytes())
    }

    pub(super) fn 整数を足す(self, 値: u64) -> Self {
        self.バイト列を足す(&値.to_le_bytes())
    }

    pub(super) fn 表記を足す(self, 値: &impl fmt::Debug) -> Self {
        self.バイト列を足す(format!("{値:?}").as_bytes())
    }

    pub(super) fn 値(self) -> u64 {
        self.0
    }

    fn バイト列を足す(self, バイト列: &[u8]) -> Self {
        Self(バイト列.iter().fold(self.0, |値, バイト| (値 ^ u64::from(*バイト)).wrapping_mul(0x0000_0100_0000_01b3)))
    }
}
