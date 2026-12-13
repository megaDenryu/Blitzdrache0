use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use crate::{アセットの要約, アセットの識別子};

/// アセットの識別子と参照先とは、先頭データから読んだファイル自身の識別子、参照先のアセットの識別子、要約(無い場合もある)をまとめた値のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct アセットの識別子と参照先 {
    識別子: アセットの識別子,
    参照先: BTreeSet<アセットの識別子>,
    要約: Option<アセットの要約>,
}

impl M不変Data for アセットの識別子と参照先 {}
impl MValueObject for アセットの識別子と参照先 {}

impl アセットの識別子と参照先 {
    /// ファイル自身の識別子と、先頭データから読み取った参照先を組にする。
    pub fn from識別子と参照先(識別子: アセットの識別子, 参照先: BTreeSet<アセットの識別子>) -> Self {
        Self::from識別子と参照先と要約(識別子, 参照先, None)
    }

    /// 同じ先頭データから読んだ識別子と参照先と要約を組にする。
    pub fn from識別子と参照先と要約(識別子: アセットの識別子, 参照先: BTreeSet<アセットの識別子>, 要約: Option<アセットの要約>) -> Self {
        Self { 識別子, 参照先, 要約 }
    }

    /// ファイル自身の識別子。
    pub fn 識別子(&self) -> アセットの識別子 {
        self.識別子
    }

    /// ファイルが内部で参照するアセットの識別子。
    pub fn 参照先のアセットの識別子set(&self) -> &BTreeSet<アセットの識別子> {
        &self.参照先
    }

    /// ファイルの種類が答えた要約を借りる。
    pub fn 要約(&self) -> Option<&アセットの要約> {
        self.要約.as_ref()
    }

    // 重なった識別子をファイルへ書き替えた結果を反映する。
    #[must_use]
    pub(crate) fn with識別子(self, 識別子: アセットの識別子) -> Self {
        Self { 識別子, ..self }
    }
}
