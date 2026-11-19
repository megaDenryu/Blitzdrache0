//! 属性の鍵: 属性を指す、名前と領域の組。

use blitz_design::{MValueObject, M不変Data};

use crate::{属性の名前, 要素の領域};

/// 属性の鍵とは、メッシュが持つ属性1つを指す、属性の名前と要素の領域の組のことである。同じ名前でも領域が違えば別の属性である。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 属性の鍵 {
    名前: 属性の名前,
    領域: 要素の領域,
}

impl M不変Data for 属性の鍵 {}
impl MValueObject for 属性の鍵 {}

impl 属性の鍵 {
    /// 属性の名前と要素の領域から、属性の鍵を作る。
    pub fn from名前と領域(名前: 属性の名前, 領域: 要素の領域) -> Self {
        Self { 名前, 領域 }
    }

    /// 属性の名前。
    pub fn 名前(&self) -> &属性の名前 {
        &self.名前
    }

    /// 属性を持つ要素の領域。
    pub fn 領域(&self) -> 要素の領域 {
        self.領域
    }
}
