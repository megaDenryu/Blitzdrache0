//! @explain 編集する場所Kind: ファイルの種類を、このエディターで編集するか、ブラウザの画面で開くかの区別。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::編集中のタブのファイルの種類Kind;

use super::種類のメニューから作るかKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 編集する場所Kind {
    /// @explain このエディターで編集する。編集中のタブのファイルになり、タブの見せ方と、種類のメニューから単独で作るかを持つ。
    このエディター {
        /// @explain タブの印と色の見せ方。
        見せ方: 編集中のタブのファイルの種類Kind,
        作り方: 種類のメニューから作るかKind,
    },
    /// @explain @contract ブラウザの画面で開く。このエディターでは編集中のタブのファイルにならず、種類のメニューにも出ない。
    ブラウザ,
}

impl M不変Data for 編集する場所Kind {}
impl MValueObject for 編集する場所Kind {}

impl 編集する場所Kind {
    /// @explain このエディターで編集するときの、タブの見せ方。ブラウザで開く種類には無い。
    pub(crate) fn find見せ方(self) -> Option<編集中のタブのファイルの種類Kind> {
        match self {
            Self::このエディター { 見せ方, .. } => Some(見せ方),
            Self::ブラウザ => None,
        }
    }

    pub(crate) fn 種類のメニューから作るか(self) -> bool {
        match self {
            Self::このエディター { 作り方, .. } => 作り方 == 種類のメニューから作るかKind::作る,
            Self::ブラウザ => false,
        }
    }

    pub(crate) fn ブラウザで開くか(self) -> bool {
        self == Self::ブラウザ
    }
}
