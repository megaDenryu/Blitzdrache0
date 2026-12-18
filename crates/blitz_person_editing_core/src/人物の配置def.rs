//! @explain 人物の配置: 暫定の配置ファイルの1件。人物をどのチャンクのどこに置くかを表す。

use blitz_chunk_editing_core::{チャンクの北西の角から測った水平の位置, チャンク座標};
use blitz_design::{MValueObject, M不変Data};

use crate::{人物の名前, 人物の識別子};

/// @explain @contract 人物の配置とは、1人の人物を置くチャンクと、そのチャンクの北西の角から測った水平の位置の組のことである。高さは持たない。
/// 位置がチャンクの中にあるかと、チャンクが世界にあるかは、シーンのファイルを読む書き出し処理で確認する。書き添えた名前は書く人が読むための控えである。
#[derive(Debug, Clone, PartialEq)]
pub struct 人物の配置 {
    識別子: 人物の識別子,
    名前: Option<人物の名前>,
    チャンク: チャンク座標,
    チャンクの中の位置: チャンクの北西の角から測った水平の位置,
}

impl M不変Data for 人物の配置 {}
impl MValueObject for 人物の配置 {}

impl 人物の配置 {
    /// @explain 人物の識別子と、置くチャンクと、チャンクの中の位置から作る。書き添えた名前は持たない。
    pub fn new(識別子: 人物の識別子, チャンク: チャンク座標, チャンクの中の位置: チャンクの北西の角から測った水平の位置) -> Self {
        Self {
            識別子,
            名前: None,
            チャンク,
            チャンクの中の位置,
        }
    }

    #[must_use]
    pub fn with名前(self, 名前: 人物の名前) -> Self {
        Self { 名前: Some(名前), ..self }
    }

    pub fn 識別子(&self) -> &人物の識別子 {
        &self.識別子
    }

    pub fn 名前(&self) -> Option<&人物の名前> {
        self.名前.as_ref()
    }

    pub fn チャンク(&self) -> チャンク座標 {
        self.チャンク
    }

    pub fn チャンクの中の位置(&self) -> チャンクの北西の角から測った水平の位置 {
        self.チャンクの中の位置
    }
}
