//! @explain @purpose プロジェクトの置き先: エクスプローラーで作るものと動かすものを入れる先が、プロジェクトの直下か、プロジェクトの中のどのフォルダーかを表す値。
//! 直下を `Option` の無しで表さないのは、無しが「直下」「消した」「選び直す行が無い」のどれにも読めるためである。

use blitz_design::{MValueObject, M不変Data};
use blitz_file::相対ディレクトリパス;

use crate::プロジェクトフォルダーの中のフォルダーの位置;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum プロジェクトの置き先 {
    直下,
    フォルダー(プロジェクトフォルダーの中のフォルダーの位置),
}

impl M不変Data for プロジェクトの置き先 {}
impl MValueObject for プロジェクトの置き先 {}

impl プロジェクトの置き先 {
    pub(crate) fn from相対ディレクトリパス(ディレクトリ: 相対ディレクトリパス) -> Self {
        if ディレクトリ.最後の名前().is_none() {
            return Self::直下;
        }
        Self::フォルダー(プロジェクトフォルダーの中のフォルダーの位置::from相対ディレクトリパス(ディレクトリ))
    }

    /// @explain 置き先のフォルダー。直下なら無い。
    pub fn フォルダー(&self) -> Option<&プロジェクトフォルダーの中のフォルダーの位置> {
        match self {
            Self::直下 => None,
            Self::フォルダー(位置) => Some(位置),
        }
    }

    pub(crate) fn to相対ディレクトリパス(&self) -> 相対ディレクトリパス {
        self.フォルダー().map_or_else(相対ディレクトリパス::根, |位置| 位置.相対ディレクトリ().clone())
    }
}
