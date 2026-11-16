//! 揃えた版: 映すモデルの表示を揃えた、開いている編集ファイルの識別子と版の組。同じ組なら揃え直さない。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{開いている編集ファイルの識別子, 編集ファイルの版};

/// 揃えた版とは、モデルの表示を揃えたときの、開いている編集ファイルの識別子と編集ファイルの版の組のことである。版は同じ開いている編集ファイルの中でだけ比べられるため、識別子と組で持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 揃えた版 {
    識別子: 開いている編集ファイルの識別子,
    版: 編集ファイルの版,
}

impl M不変Data for 揃えた版 {}
impl MValueObject for 揃えた版 {}

impl 揃えた版 {
    /// 識別子と版から作る。
    pub(super) fn new(識別子: 開いている編集ファイルの識別子, 版: 編集ファイルの版) -> Self {
        Self { 識別子, 版 }
    }
}
