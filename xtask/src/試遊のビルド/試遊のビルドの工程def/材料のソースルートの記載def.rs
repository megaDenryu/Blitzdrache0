//! @explain @coupled 材料のソースルートの絶対パスを、開発中のビルドフォルダーのファイルへ記す境界。ファイルの形と書き方は `blitz_dev_build_record` が持つ。

use blitz_dev_build_record::材料のソースルートのファイル;
use blitz_file::絶対ディレクトリパス;

use super::super::試遊のビルドerror::試遊のビルドError;

pub(super) struct 材料のソースルートの記載 {
    ファイル: 材料のソースルートのファイル,
    材料のソースルート: 絶対ディレクトリパス,
}

impl 材料のソースルートの記載 {
    pub(super) fn fromファイルと材料のソースルート(ファイル: 材料のソースルートのファイル, 材料のソースルート: 絶対ディレクトリパス) -> Self {
        Self { ファイル, 材料のソースルート }
    }

    pub(super) fn try_write材料のソースルート(&self) -> Result<(), 試遊のビルドError> {
        self.ファイル.try_write材料のソースルート(&self.材料のソースルート).map_err(試遊のビルドError::材料のソースルートの書き込み失敗)
    }
}
