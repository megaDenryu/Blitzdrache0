//! 起動時に見つけた保存済みのときの自動保存のファイルと、削除に失敗したときに報告する元の保存先を持つ。

use blitz_design::{MValueObject, M不変Data};

use crate::自動保存のファイルdef::自動保存のファイル;
use crate::{プロジェクトフォルダーからの相対パス, 保存先, 自動保存Error};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 見つけた保存済みのときの自動保存のファイル {
    ファイルの場所: 保存先,
    自動保存の相対パス: プロジェクトフォルダーからの相対パス,
    元の相対パス: Option<プロジェクトフォルダーからの相対パス>,
    元の表記: String,
}

impl M不変Data for 見つけた保存済みのときの自動保存のファイル {}
impl MValueObject for 見つけた保存済みのときの自動保存のファイル {}

impl 見つけた保存済みのときの自動保存のファイル {
    pub(crate) fn new(
        ファイルの場所: 保存先, 自動保存の相対パス: プロジェクトフォルダーからの相対パス, 元の相対パス: Option<プロジェクトフォルダーからの相対パス>, 元の表記: String
    ) -> Self {
        Self {
            ファイルの場所,
            自動保存の相対パス,
            元の相対パス,
            元の表記,
        }
    }

    pub(crate) fn try_消す(&self) -> Result<(), 自動保存Error> {
        自動保存のファイル::try_ファイルを消す(&self.ファイルの場所).map_err(|失敗| match &self.元の相対パス {
            Some(元の相対パス) => 自動保存Error::from削除失敗(元の相対パス.clone(), 失敗),
            None => 自動保存Error::from元の保存先の表記と削除失敗(self.自動保存の相対パス.clone(), self.元の表記.clone(), 失敗),
        })
    }
}
