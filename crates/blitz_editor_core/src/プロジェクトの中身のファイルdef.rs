//! @explain エクスプローラーに見せるファイル1つ。位置と、自動保存の有無を持つ。

use blitz_design::{MValueObject, M不変Data};

use crate::{プロジェクトフォルダーの中のファイルの位置, 自動保存の有無};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct プロジェクトの中身のファイル {
    位置: プロジェクトフォルダーの中のファイルの位置,
    自動保存: 自動保存の有無,
}

impl M不変Data for プロジェクトの中身のファイル {}
impl MValueObject for プロジェクトの中身のファイル {}

impl プロジェクトの中身のファイル {
    pub(crate) fn from位置と自動保存の有無(位置: プロジェクトフォルダーの中のファイルの位置, 自動保存: 自動保存の有無) -> Self {
        Self { 位置, 自動保存 }
    }

    /// @explain ファイルの位置。自動保存の有無が「元のファイルが無い」のときは、元のファイルがあるはずだった位置である。
    pub fn 位置(&self) -> &プロジェクトフォルダーの中のファイルの位置 {
        &self.位置
    }

    /// @explain 復旧の候補になる自動保存のファイルがあるか。
    pub fn 自動保存(&self) -> 自動保存の有無 {
        self.自動保存
    }
}
