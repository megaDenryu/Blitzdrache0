//! 置いた人物: 名簿の1人。識別子と名前と置いた位置を持つ。

use blitz_design::{MValueObject, M不変Data};

use crate::{人物の名前, 人物の識別子, 人物を置いた位置};

/// 置いた人物とは、名簿の1人であり、識別子と名前と置いた位置を持つ値のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 置いた人物 {
    識別子: 人物の識別子,
    名前: 人物の名前,
    置いた位置: 人物を置いた位置,
}

impl M不変Data for 置いた人物 {}
impl MValueObject for 置いた人物 {}

impl 置いた人物 {
    /// 識別子と名前と置いた位置から作る。
    pub fn new(識別子: 人物の識別子, 名前: 人物の名前, 置いた位置: 人物を置いた位置) -> Self {
        Self { 識別子, 名前, 置いた位置 }
    }

    /// 人物の識別子。名簿の中で重ならない。
    pub fn 識別子(&self) -> &人物の識別子 {
        &self.識別子
    }

    /// 人物の名前。ほかの人物と重なってよい。
    pub fn 名前(&self) -> &人物の名前 {
        &self.名前
    }

    /// 人物を置いた位置。
    pub fn 置いた位置(&self) -> 人物を置いた位置 {
        self.置いた位置
    }
}
