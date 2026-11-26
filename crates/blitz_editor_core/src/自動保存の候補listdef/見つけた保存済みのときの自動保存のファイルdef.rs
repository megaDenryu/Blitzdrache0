//! 起動時に見つけた保存済みのときの自動保存のファイルと、削除に失敗したときに報告する元の保存先を持つ。

use blitz_design::{MValueObject, M不変Data};

use crate::{プロジェクトフォルダーからの相対パス, 保存先, 自動保存Error};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 見つけた保存済みのときの自動保存のファイル {
    ファイルの場所: 保存先,
    元の保存先: 元の保存先,
}

// 起動時の削除失敗で、元の保存先を相対パスと表記のどちらで報告できるか。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 元の保存先 {
    相対パスが分かる(プロジェクトフォルダーからの相対パス),
    表記だけが分かる {
        自動保存の相対パス: プロジェクトフォルダーからの相対パス,
        元の表記: String,
    },
}

impl M不変Data for 元の保存先 {}
impl MValueObject for 元の保存先 {}

impl M不変Data for 見つけた保存済みのときの自動保存のファイル {}
impl MValueObject for 見つけた保存済みのときの自動保存のファイル {}

impl 見つけた保存済みのときの自動保存のファイル {
    pub(crate) fn from場所と元の保存先(ファイルの場所: 保存先, 元の保存先: 元の保存先) -> Self {
        Self { ファイルの場所, 元の保存先 }
    }

    #[cfg(test)]
    pub(crate) fn 場所(&self) -> &保存先 {
        &self.ファイルの場所
    }

    pub(crate) fn try_消す(&self) -> Result<(), 自動保存Error> {
        self.ファイルの場所.ファイル().try_無ければ良しとして消す().map_err(|失敗| match &self.元の保存先 {
            元の保存先::相対パスが分かる(元の相対パス) => 自動保存Error::from削除失敗(元の相対パス.clone(), 失敗),
            元の保存先::表記だけが分かる { 自動保存の相対パス, 元の表記 } => 自動保存Error::from元の保存先の表記と削除失敗(自動保存の相対パス.clone(), 元の表記.clone(), 失敗),
        })
    }
}
