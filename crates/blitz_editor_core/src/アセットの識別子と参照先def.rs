use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use crate::アセットの識別子;

/// アセットの識別子と参照先とは、先頭データから読んだファイル自身の識別子と、そのファイルが参照するアセットの識別子の集まりのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct アセットの識別子と参照先 {
    識別子: アセットの識別子,
    参照先: BTreeSet<アセットの識別子>,
}

impl M不変Data for アセットの識別子と参照先 {}
impl MValueObject for アセットの識別子と参照先 {}

impl アセットの識別子と参照先 {
    /// ファイル自身の識別子と、先頭データから読み取った参照先を組にする。
    pub fn from識別子と参照先(識別子: アセットの識別子, 参照先: BTreeSet<アセットの識別子>) -> Self {
        Self { 識別子, 参照先 }
    }

    /// ファイル自身の識別子。
    pub fn 識別子(&self) -> アセットの識別子 {
        self.識別子
    }

    /// ファイルが中に置いてたどるアセットの識別子。
    pub fn 参照先のアセットの識別子set(&self) -> &BTreeSet<アセットの識別子> {
        &self.参照先
    }
}
