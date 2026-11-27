//! 共有される器官の絵。

use blitz_design::M共有される不変Data;

use super::器官の絵;

/// 共有される器官の絵とは、器官の絵のトレイトの値を1つ包み、`Arc` で共有して読む値のことである。
/// 器官の絵の実装の型は、作った後に中身を書き換えない値でなければならない。トレイトは書き換えないことを型で表せないので、この型の名前がその約束を担う。
#[derive(Debug)]
pub(super) struct 共有される器官の絵 {
    中身: Box<dyn 器官の絵>,
}

impl M共有される不変Data for 共有される器官の絵 {}

impl 共有される器官の絵 {
    /// 器官の絵の値から作る。
    pub(super) fn from絵(絵: impl 器官の絵 + 'static) -> Self {
        Self { 中身: Box::new(絵) }
    }

    /// 包んだ器官の絵を、トレイトの参照として見る。
    pub(super) fn as器官の絵(&self) -> &dyn 器官の絵 {
        &*self.中身
    }
}
