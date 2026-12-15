//! 編集する場所Kind: ファイルの種類を、このエディターで編集するか、ブラウザの画面で開くかの区別。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::{シーンのファイルかKind, 編集中のタブのファイルの種類Kind};

use super::種類のメニューから作るかKind;

/// 編集する場所Kindとは、ファイルの種類を編集する場所が、このエディターか、ブラウザの画面かの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 編集する場所Kind {
    /// このエディターで編集する。編集中のタブのファイルになり、タブの見せ方と、種類のメニューから単独で作るかを持つ。
    このエディター {
        /// タブの印と色の見せ方。
        見せ方: 編集中のタブのファイルの種類Kind,
        /// 種類のメニューから単独で作るか。
        作り方: 種類のメニューから作るかKind,
    },
    /// ブラウザの画面で開く。このエディターでは編集中のタブのファイルにならず、種類のメニューにも出ない。
    ブラウザ,
}

impl M不変Data for 編集する場所Kind {}
impl MValueObject for 編集する場所Kind {}

impl 編集する場所Kind {
    /// このエディターで編集するときの、タブの見せ方。ブラウザで開く種類には無い。
    pub(crate) fn find見せ方(self) -> Option<編集中のタブのファイルの種類Kind> {
        match self {
            Self::このエディター { 見せ方, .. } => Some(見せ方),
            Self::ブラウザ => None,
        }
    }

    /// 種類のメニューから単独で作る種類か。
    pub(crate) fn 種類のメニューから作るか(self) -> bool {
        match self {
            Self::このエディター { 作り方, .. } => 作り方 == 種類のメニューから作るかKind::作る,
            Self::ブラウザ => false,
        }
    }

    /// シーンのファイルの種類か。タブの見せ方がシーンのファイルの種類であるものが当たる。ブラウザで開く種類は当たらない。
    pub(crate) fn シーンのファイルか(self) -> シーンのファイルかKind {
        if matches!(self.find見せ方(), Some(編集中のタブのファイルの種類Kind::世界のファイル)) {
            シーンのファイルかKind::シーンのファイル
        } else {
            シーンのファイルかKind::シーンのファイル以外
        }
    }

    /// ブラウザの画面で開く種類か。
    pub(crate) fn ブラウザで開くか(self) -> bool {
        self == Self::ブラウザ
    }
}
