//! @explain 置いた人物: 名簿の1人。識別子と名前と置いた位置を持つ。

use blitz_design::{MEntity, M不変Data, M不変Entity};

use crate::{人物の名前, 人物の識別子, 人物を置いた位置};

/// @explain @contract 置いた人物とは、名簿の1人であり、識別子と名前と置いた位置を持つもののことである。同一性は識別子で決まり、名前と置いた位置が同じでも識別子が違えば別の人物である。
#[derive(Debug, Clone, PartialEq)]
pub struct 置いた人物 {
    識別子: 人物の識別子,
    名前: 人物の名前,
    置いた位置: 人物を置いた位置,
}

impl M不変Data for 置いた人物 {}
impl M不変Entity for 置いた人物 {}

impl MEntity for 置いた人物 {
    type 識別子 = 人物の識別子;

    fn 識別子(&self) -> &人物の識別子 {
        &self.識別子
    }
}

impl 置いた人物 {
    pub fn new(識別子: 人物の識別子, 名前: 人物の名前, 置いた位置: 人物を置いた位置) -> Self {
        Self { 識別子, 名前, 置いた位置 }
    }

    /// @contract 人物の識別子。名簿の中で重ならない。
    pub fn 識別子(&self) -> &人物の識別子 {
        &self.識別子
    }

    /// @contract 人物の名前。ほかの人物と重なってよい。
    pub fn 名前(&self) -> &人物の名前 {
        &self.名前
    }

    pub fn 置いた位置(&self) -> 人物を置いた位置 {
        self.置いた位置
    }
}
