use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use crate::{アセットの要約, アセットの識別子, アセットの識別子と参照先, ファイルの種類の名前, プロジェクトフォルダーからの相対パス};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct アセットの識別子の表の項目 {
    種類の名前: ファイルの種類の名前,
    相対パス: プロジェクトフォルダーからの相対パス,
    保存した先頭データの解析結果: アセットの識別子と参照先,
}

impl M不変Data for アセットの識別子の表の項目 {}
impl MValueObject for アセットの識別子の表の項目 {}

impl アセットの識別子の表の項目 {
    pub(super) fn from種類の名前と相対パスと先頭データの解析結果(
        種類の名前: ファイルの種類の名前, 相対パス: プロジェクトフォルダーからの相対パス, 保存した先頭データの解析結果: アセットの識別子と参照先
    ) -> Self {
        Self {
            種類の名前,
            相対パス,
            保存した先頭データの解析結果,
        }
    }

    pub fn 識別子(&self) -> アセットの識別子 {
        self.保存した先頭データの解析結果.識別子()
    }

    pub fn 種類の名前(&self) -> &ファイルの種類の名前 {
        &self.種類の名前
    }

    pub fn 相対パス(&self) -> &プロジェクトフォルダーからの相対パス {
        &self.相対パス
    }

    pub fn 保存した参照先のアセットの識別子set(&self) -> &BTreeSet<アセットの識別子> {
        self.保存した先頭データの解析結果.参照先のアセットの識別子set()
    }

    pub fn 保存した要約(&self) -> Option<&アセットの要約> {
        self.保存した先頭データの解析結果.要約()
    }

    #[must_use]
    pub(super) fn with保存した先頭データの解析結果(&self, 保存した先頭データの解析結果: アセットの識別子と参照先) -> Self {
        Self::from種類の名前と相対パスと先頭データの解析結果(self.種類の名前.clone(), self.相対パス.clone(), 保存した先頭データの解析結果)
    }
}
