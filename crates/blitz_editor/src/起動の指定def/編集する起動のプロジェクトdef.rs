//! 人が編集する起動で使うフォルダーの選択。引数のフォルダーでは、設定を当てる前に目印を読む。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::絶対ディレクトリパス;
use crate::プロジェクトの目印def::{プロジェクトの目印, 目印のreadError};

/// 編集する起動のプロジェクトとは、前回のフォルダーか、引数のフォルダーかの区別のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 編集する起動のプロジェクト {
    前回のフォルダー,
    引数のフォルダー(絶対ディレクトリパス),
}

impl M不変Data for 編集する起動のプロジェクト {}
impl MValueObject for 編集する起動のプロジェクト {}

impl 編集する起動のプロジェクト {
    pub(crate) fn try_起動のフォルダー(&self, 前回: Option<&絶対ディレクトリパス>) -> Result<Option<絶対ディレクトリパス>, 目印のreadError> {
        match self {
            Self::前回のフォルダー => Ok(前回.cloned()),
            Self::引数のフォルダー(フォルダー) => {
                プロジェクトの目印::try_read(フォルダー)?;
                Ok(Some(フォルダー.clone()))
            }
        }
    }
}
