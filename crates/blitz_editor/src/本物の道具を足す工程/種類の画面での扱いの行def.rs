//! @explain 種類の画面での扱いの行: 種類の画面での扱いの表の1行。鍵で探した種類の、画面の呼び名と編集する場所とシーンのファイルかとエクスプローラーの行の記号の組。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::{シーンのファイルかKind, 記号};

use super::{種類の画面の呼び名, 編集する場所Kind};

/// @proof @explain 種類の画面での扱いの行とは、ファイルの種類1つの、画面の呼び名と編集する場所とシーンのファイルかの区別とエクスプローラーの行の記号の組のことである。表は、種類を見分ける鍵からこの行を探す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 種類の画面での扱いの行 {
    画面の呼び名: 種類の画面の呼び名,
    編集する場所: 編集する場所Kind,
    シーンのファイルか: シーンのファイルかKind,
    記号: 記号,
}

impl M不変Data for 種類の画面での扱いの行 {}
impl MValueObject for 種類の画面での扱いの行 {}

impl 種類の画面での扱いの行 {
    pub(crate) fn new(画面の呼び名: 種類の画面の呼び名, 編集する場所: 編集する場所Kind, シーンのファイルか: シーンのファイルかKind, 記号: 記号) -> Self {
        Self {
            画面の呼び名,
            編集する場所,
            シーンのファイルか,
            記号,
        }
    }

    pub(crate) fn 画面の呼び名(self) -> 種類の画面の呼び名 {
        self.画面の呼び名
    }

    pub(crate) fn 編集する場所(self) -> 編集する場所Kind {
        self.編集する場所
    }

    /// @explain @contract シーンのファイルの種類かの区別。タブの見せ方から決めず、表の行が明示して持つ。
    pub(crate) fn シーンのファイルか(self) -> シーンのファイルかKind {
        self.シーンのファイルか
    }

    pub(crate) fn 記号(self) -> 記号 {
        self.記号
    }
}
