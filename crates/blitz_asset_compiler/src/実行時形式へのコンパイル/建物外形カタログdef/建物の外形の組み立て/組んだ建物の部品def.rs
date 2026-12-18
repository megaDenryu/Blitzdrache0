//! @explain 組んだ建物の部品: 恒等の姿勢で組んだ建物が置いた部品1種類の、識別子と、部品の形を持つファイル。

use blitz_assembly::部品ID;
use blitz_file::絶対ファイルパス;

/// @explain 組んだ建物の部品とは、恒等の姿勢で組んだ建物が置いた部品1種類の、識別子と、その部品の形を持つglTFのファイルの組のことである。
#[derive(Debug, Clone)]
pub struct 組んだ建物の部品 {
    部品: 部品ID,
    ファイル: 絶対ファイルパス,
}

impl 組んだ建物の部品 {
    pub(super) fn new(部品: 部品ID, ファイル: 絶対ファイルパス) -> Self {
        Self { 部品, ファイル }
    }

    pub fn 部品(&self) -> &部品ID {
        &self.部品
    }

    /// @explain 部品の形を持つglTFのファイル。
    pub fn ファイル(&self) -> &絶対ファイルパス {
        &self.ファイル
    }
}
