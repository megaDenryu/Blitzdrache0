//! 区切りの見出し: 木を持つファイルの区切り1つに、木の一覧が付ける見出しの文。

use blitz_design::{MValueObject, M不変Data};

/// 区切りの見出しとは、木を持つファイルの区切り1つ(プレハブの根・世界のチャンク)について、木の一覧の区切りの行に出す文のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 区切りの見出し(String);

impl M不変Data for 区切りの見出し {}
impl MValueObject for 区切りの見出し {}

impl 区切りの見出し {
    /// 見出しの文から作る。
    pub fn from文字列(文字列: String) -> Self {
        Self(文字列)
    }

    /// 見出しの文。
    pub fn 文字列(&self) -> &str {
        &self.0
    }
}
