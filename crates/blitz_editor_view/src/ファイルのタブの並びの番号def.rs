//! @explain @purpose ファイルのタブの並びの番号: 層6がその描画で渡したファイルのタブの表示の列の中の、タブ1つの位置。層4のタブの領域が、押されたタブを層6へ返すときに使う。層6は、同じ描画で作った列からタブの相手へ戻す。
use blitz_design::{MValueObject, M不変Data};

/// @explain @contract ファイルのタブの並びの番号とは、その描画で渡したファイルのタブの表示の列の中の、先頭を0とするタブの位置のことである。別の描画の列の番号と比べない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ファイルのタブの並びの番号(usize);
impl M不変Data for ファイルのタブの並びの番号 {}
impl MValueObject for ファイルのタブの並びの番号 {}
impl ファイルのタブの並びの番号 {
    pub fn from列の中の位置(位置: usize) -> Self {
        Self(位置)
    }
    /// @explain @purpose 列の中の位置。層6が同じ描画の列を参照するために読む。
    pub fn 列の中の位置(self) -> usize {
        self.0
    }
}
