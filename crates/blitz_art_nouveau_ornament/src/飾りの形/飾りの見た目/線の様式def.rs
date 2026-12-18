//! 線の様式。

use crate::描く操作の列::{描く操作の列, 線の端, 線の継ぎ目};
use crate::色::色;

/// @explain @external 線の様式とは、線を引くときの色・太さ・端・継ぎ目のことである。CSS の `stroke`・`stroke-width`・`stroke-linecap`・`stroke-linejoin` に当たる。
#[derive(Debug, Clone, Copy)]
pub(super) struct 線の様式 {
    色: 色,
    太さ: f64,
    端: 線の端,
    継ぎ目: 線の継ぎ目,
}

impl 線の様式 {
    /// @explain 色と太さから作る。端は平らで、継ぎ目は丸い(飾りの二重線の `stroke-linejoin: round`)。
    pub(super) fn from色と太さ(色: 色, 太さ: f64) -> Self {
        Self {
            色,
            太さ,
            端: 線の端::平ら,
            継ぎ目: 線の継ぎ目::丸,
        }
    }

    /// @explain @external 端と継ぎ目を丸くした線の様式。CSS の `stroke-linecap: round; stroke-linejoin: round`。
    #[must_use]
    pub(super) fn with丸い端(self) -> Self {
        Self { 端: 線の端::丸, ..self }
    }

    /// @explain @external 継ぎ目を CSS の既定(マイター)にした線の様式。
    #[must_use]
    pub(super) fn withマイターの継ぎ目(self) -> Self {
        Self {
            継ぎ目: 線の継ぎ目::マイター, ..self
        }
    }

    /// @explain 描く操作の列の線の色・太さ・端・継ぎ目を、この様式にする。
    pub(super) fn 列へ設定する(&self, 列: &mut 描く操作の列) {
        列.set線の色(self.色);
        列.set線の太さ(self.太さ);
        列.set線の端(self.端);
        列.set線の継ぎ目(self.継ぎ目);
    }
}
