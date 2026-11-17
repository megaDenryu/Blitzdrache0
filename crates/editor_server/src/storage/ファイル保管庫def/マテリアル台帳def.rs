//! マテリアル台帳の読み書き。持つのは台帳1ファイルのパスだけである。

use blitz_file::絶対ファイルパス;

use super::jsonの入出力::{try_json構造体を保存する, try_json構造体を読む};
use super::編集データディレクトリdef::編集データディレクトリ;
use crate::resource::マテリアル台帳;
use crate::storage::{保存要求Error, 正本ファイルのreadError};

/// マテリアル台帳の保管係とは、マテリアル台帳の正本のファイルを読み書きする係のことである。
#[derive(Clone)]
pub(super) struct マテリアル台帳の保管係 {
    ファイル: 絶対ファイルパス,
}

impl マテリアル台帳の保管係 {
    pub(super) fn new(ディレクトリ: &編集データディレクトリ) -> Self {
        Self {
            ファイル: ディレクトリ.マテリアル台帳のファイル().clone(),
        }
    }

    pub(super) fn try_読む(&self) -> Result<Option<マテリアル台帳>, 正本ファイルのreadError> {
        try_json構造体を読む(&self.ファイル)
    }

    pub(super) fn try_検証して保存する(&self, データ: マテリアル台帳) -> Result<(), 保存要求Error> {
        データ.check()?;
        try_json構造体を保存する(&self.ファイル, &データ)
    }
}
