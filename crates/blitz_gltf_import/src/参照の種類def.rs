//! @explain 参照の種類: URI が指す先の種類。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 参照の種類 {
    /// @explain data: の URI であり、中身が URI の中にある。
    データURI,
    /// @explain 選んだファイルのフォルダーから読む相対パスである。
    相対パス,
    /// @contract data: 以外の scheme を持つか、絶対パスであり、読み込みを許可しない参照先である。
    許可しない参照先,
}

impl M不変Data for 参照の種類 {}
impl MValueObject for 参照の種類 {}
