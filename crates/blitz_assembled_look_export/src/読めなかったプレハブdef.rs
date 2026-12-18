//! @explain 読めなかったプレハブ: プロジェクトの中のプレハブのファイルのうち、アセットの識別子を読めなかったもの。

use blitz_design::{MValueObject, M不変Data};

/// @explain @purpose 読めなかったプレハブとは、プロジェクトの中のプレハブのファイル1つのうち、アセットの識別子を読めなかったものの、位置と理由の組のことである。書き出しは、このファイルを飛ばして進め、報告に載せる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 読めなかったプレハブ {
    位置: String,
    理由: String,
}

impl M不変Data for 読めなかったプレハブ {}
impl MValueObject for 読めなかったプレハブ {}

impl 読めなかったプレハブ {
    pub(crate) fn from位置と理由(位置: String, 理由: String) -> Self {
        Self { 位置, 理由 }
    }

    /// @explain プロジェクトフォルダーからの相対の位置の表記。
    pub(crate) fn 位置(&self) -> &str {
        &self.位置
    }

    pub(crate) fn 理由(&self) -> &str {
        &self.理由
    }
}
