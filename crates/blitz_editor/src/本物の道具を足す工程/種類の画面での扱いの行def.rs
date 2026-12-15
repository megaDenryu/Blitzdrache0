//! 種類の画面での扱いの行: 種類の画面での扱いの表の1行。鍵で探した種類の、画面の呼び名と編集する場所の組。

use blitz_design::{MValueObject, M不変Data};

use super::{種類の画面の呼び名, 編集する場所Kind};

/// 種類の画面での扱いの行とは、ファイルの種類1つの、画面の呼び名と編集する場所の組のことである。表は、種類を見分ける鍵からこの行を探す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 種類の画面での扱いの行 {
    画面の呼び名: 種類の画面の呼び名,
    編集する場所: 編集する場所Kind,
}

impl M不変Data for 種類の画面での扱いの行 {}
impl MValueObject for 種類の画面での扱いの行 {}

impl 種類の画面での扱いの行 {
    /// 画面の呼び名と編集する場所から作る。
    pub(crate) fn new(画面の呼び名: 種類の画面の呼び名, 編集する場所: 編集する場所Kind) -> Self {
        Self { 画面の呼び名, 編集する場所 }
    }

    /// 利用者へ見せる名前。
    pub(crate) fn 画面の呼び名(self) -> 種類の画面の呼び名 {
        self.画面の呼び名
    }

    /// 編集する場所。
    pub(crate) fn 編集する場所(self) -> 編集する場所Kind {
        self.編集する場所
    }
}
