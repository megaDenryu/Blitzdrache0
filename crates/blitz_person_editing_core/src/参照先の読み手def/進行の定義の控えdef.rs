//! @explain 進行の定義の控え: 進行の定義のファイルを読んだ結果を、読む前に調べたファイルの更新情報と一緒に持つ。ファイルが変わったときだけ読み直す。

use std::sync::Arc;

use blitz_editor_core::プロジェクトフォルダー;
use blitz_progress_editing_core::進行のフォルダー;

use super::ファイルの更新情報def::ファイルの更新情報;
use super::更新情報つきの控えdef::更新情報つきの控え;
use super::読んだ進行の定義def::読んだ進行の定義;

pub(super) struct 進行の定義の控え {
    フォルダー: 進行のフォルダー,
    控え: 更新情報つきの控え<読んだ進行の定義>,
}

impl 進行の定義の控え {
    pub(super) fn fromプロジェクトフォルダー(プロジェクトフォルダー: &プロジェクトフォルダー) -> Self {
        Self {
            フォルダー: 進行のフォルダー::fromプロジェクトフォルダー(プロジェクトフォルダー),
            控え: 更新情報つきの控え::default(),
        }
    }

    // @explain ファイルの更新情報が控えた更新情報と同じなら、控えた結果を返す。違えば読み直して控え直す。
    pub(super) fn read進行の定義(&mut self) -> Arc<読んだ進行の定義> {
        let 更新情報 = ファイルの更新情報::fromファイル(self.フォルダー.ファイル());
        match self.控え.find同じ更新情報の値(&更新情報) {
            Some(控えた) => 控えた,
            None => self.控え.set更新情報と値(更新情報, 読んだ進行の定義::fromフォルダー(&self.フォルダー)),
        }
    }
}
