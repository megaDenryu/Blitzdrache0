//! @explain 組んだ建物の置き方: 恒等の姿勢で組んだ建物の中で、部品を1件置いた置き方。どの部品を、根から見てどこへ置くかを持つ。

use blitz_assembly::部品ID;
use blitz_engine::個体配置;

/// @explain 組んだ建物の置き方とは、恒等の姿勢で組んだ建物が部品を1件置いた置き方のことである。部品の識別子と、根から測った部品の配置の組を持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct 組んだ建物の置き方 {
    部品: 部品ID,
    配置: 個体配置,
}

impl 組んだ建物の置き方 {
    pub(super) fn new(部品: 部品ID, 配置: 個体配置) -> Self {
        Self { 部品, 配置 }
    }

    pub fn 部品(&self) -> &部品ID {
        &self.部品
    }

    /// @explain 根から測った部品の配置。
    pub fn 配置(&self) -> 個体配置 {
        self.配置
    }
}
