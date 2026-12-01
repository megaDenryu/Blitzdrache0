//! 頂点の変位: 画面が渡す、頂点1つと、その頂点を動かす変位の組。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 変位};

use crate::頂点の識別子;

/// 頂点の変位とは、動かす頂点を識別子で指した値と、その頂点を動かすローカルの変位の組のことである。頂点の変位Listの要素であり、画面が頂点の変位Listを作るときに作る。
#[derive(Debug, Clone, PartialEq)]
pub struct 頂点の変位 {
    頂点: 頂点の識別子,
    変位: 変位<ローカル>,
}

impl M不変Data for 頂点の変位 {}
impl MValueObject for 頂点の変位 {}

impl 頂点の変位 {
    /// 動かす頂点の識別子と、その頂点を動かすローカルの変位から作る。同じ頂点が重なっていないかと変位の有限性は、頂点の変位Listを作るときに確認する。
    pub fn from頂点と変位(頂点: 頂点の識別子, 変位: 変位<ローカル>) -> Self {
        Self { 頂点, 変位 }
    }

    /// 動かす頂点の識別子。
    pub fn 頂点(&self) -> &頂点の識別子 {
        &self.頂点
    }

    /// 頂点を動かすローカルの変位。
    pub fn 変位(&self) -> 変位<ローカル> {
        self.変位
    }
}
