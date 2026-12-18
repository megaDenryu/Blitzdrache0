//! @explain @purpose 描画のために保存先から読んだ1つのアセット。種類を問わず控えるため、中身の型を消して持つ。

use std::any::Any;
use std::collections::BTreeSet;

use crate::{アセットの識別子, アセットの識別子で開くError, ファイルの種類, ファイルの追加Error, プロジェクトフォルダーの下の保存先};

/// @explain 読んだアセットとは、描画のために保存先から読んだ中身と、その中身が参照するアセットの識別子の組のことである。
pub(crate) struct 読んだアセット {
    中身: Box<dyn Any + Send>,
    参照先: BTreeSet<アセットの識別子>,
}

impl 読んだアセット {
    pub(crate) fn try_read<種類: ファイルの種類>(種類: &種類, 識別子: アセットの識別子, 保存先: プロジェクトフォルダーの下の保存先) -> Result<Self, アセットの識別子で開くError> {
        let 読んだ = 保存先
            .保存先()
            .try_read保存先から読んだファイル::<種類::編集ファイル>()
            .map_err(ファイルの追加Error::from編集ファイルを開くerror)
            .map_err(アセットの識別子で開くError::開けない)?;
        let 中身 = 読んだ.ファイルと使い回す符号化結果.intoファイル();
        if 種類.編集ファイルのアセットの識別子(&中身) != Some(識別子) {
            return Err(アセットの識別子で開くError::表と中身が食い違う {
                相対パス: 保存先.相対パス().clone()
            });
        }
        Ok(Self {
            参照先: 種類.参照先のアセットの識別子set(&中身),
            中身: Box::new(中身),
        })
    }

    pub(crate) fn find中身<中身: 'static>(&self) -> Option<&中身> {
        self.中身.downcast_ref()
    }

    pub(crate) fn 参照先(&self) -> &BTreeSet<アセットの識別子> {
        &self.参照先
    }
}
