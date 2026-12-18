//! @explain @purpose 等高線の番号: 見下ろし図の下書きの等高線の一覧の中で、1本の等高線を指す番号。
//! 番号が一覧の中にあるかは、番号だけでは決まらないため、使うときに一覧と合わせて確認する(見下ろし図Commandの検査)。

use blitz_design::{MValueObject, M不変Data};

/// @explain 等高線の番号とは、見下ろし図の下書きの等高線の一覧の中で1本の等高線を指す、最初を0とする番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 等高線の番号(usize);

impl M不変Data for 等高線の番号 {}
impl MValueObject for 等高線の番号 {}

impl 等高線の番号 {
    /// @explain 最初を0とする一覧の中の位置から作る。
    pub const fn from一覧の中の位置(位置: usize) -> Self {
        Self(位置)
    }

    /// @explain 最初を0とする一覧の中の位置。
    pub const fn 一覧の中の位置(&self) -> usize {
        self.0
    }
}
