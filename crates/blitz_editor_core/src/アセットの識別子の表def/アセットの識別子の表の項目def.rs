use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use crate::{アセットの識別子, ファイルの種類の名前, プロジェクトフォルダーからの相対パス};

/// アセットの識別子の表の項目とは、アセットの識別子を持つファイル1つの、識別子・種類の名前・相対パス・保存した参照先の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct アセットの識別子の表の項目 {
    識別子: アセットの識別子,
    種類の名前: ファイルの種類の名前,
    相対パス: プロジェクトフォルダーからの相対パス,
    保存した参照先: BTreeSet<アセットの識別子>,
}

impl M不変Data for アセットの識別子の表の項目 {}
impl MValueObject for アセットの識別子の表の項目 {}

impl アセットの識別子の表の項目 {
    pub(super) fn from識別子と種類の名前と相対パスと参照先(
        識別子: アセットの識別子,
        種類の名前: ファイルの種類の名前,
        相対パス: プロジェクトフォルダーからの相対パス,
        保存した参照先: BTreeSet<アセットの識別子>,
    ) -> Self {
        Self { 識別子, 種類の名前, 相対パス, 保存した参照先 }
    }

    /// ファイルが持つアセットの識別子。
    pub fn 識別子(&self) -> アセットの識別子 {
        self.識別子
    }

    /// ファイルの種類の名前。
    pub fn 種類の名前(&self) -> &ファイルの種類の名前 {
        &self.種類の名前
    }

    /// プロジェクトフォルダーからの相対パス。
    pub fn 相対パス(&self) -> &プロジェクトフォルダーからの相対パス {
        &self.相対パス
    }

    /// ファイルの先頭データから読んだ参照先のアセットの識別子。
    pub fn 保存した参照先のアセットの識別子set(&self) -> &BTreeSet<アセットの識別子> {
        &self.保存した参照先
    }

    #[must_use]
    pub(super) fn with保存した参照先(&self, 保存した参照先: BTreeSet<アセットの識別子>) -> Self {
        Self::from識別子と種類の名前と相対パスと参照先(self.識別子, self.種類の名前.clone(), self.相対パス.clone(), 保存した参照先)
    }
}
