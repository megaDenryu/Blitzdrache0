//! シーンビューの控えの鍵: 作業ごとのシーンビューの控えが、控えを1つ見分けるための、作業とシーンビューの番号の組。
//! 作業を替えて戻るときに、シーンビューを作業と番号の組で控え、戻ったときにその組の控えで開く(説明書「2.9 パネルの並べ方の保存」)。保存するシーンビューの状態の表の鍵も、同じ組である。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::{シーンビューの番号, 作業の種類Kind};

/// シーンビューの控えの鍵とは、どの作業のどの番号のシーンビューかを表す、作業とシーンビューの番号の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct シーンビューの控えの鍵 {
    作業: 作業の種類Kind,
    番号: シーンビューの番号,
}

impl M不変Data for シーンビューの控えの鍵 {}
impl MValueObject for シーンビューの控えの鍵 {}

impl シーンビューの控えの鍵 {
    /// 作業とシーンビューの番号から作る。
    pub(crate) fn new(作業: 作業の種類Kind, 番号: シーンビューの番号) -> Self {
        Self { 作業, 番号 }
    }

    /// 作業。
    pub(crate) fn 作業(&self) -> 作業の種類Kind {
        self.作業
    }

    /// シーンビューの番号。
    pub(crate) fn 番号(&self) -> シーンビューの番号 {
        self.番号
    }
}
