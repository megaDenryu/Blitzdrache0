//! @explain 配置の控え: 暫定の配置ファイルを読んだ結果を、読む前に調べたファイルの更新情報と一緒に持つ。ファイルが変わったときだけ読み直す。

use std::sync::Arc;

use blitz_editor_core::プロジェクトフォルダー;
use blitz_file::絶対ファイルパス;

use super::ファイルの更新情報def::ファイルの更新情報;
use super::更新情報つきの控えdef::更新情報つきの控え;
use super::読んだ配置def::読んだ配置;
use crate::人物定義のパス;

pub(super) struct 配置の控え {
    ファイル: 絶対ファイルパス,
    控え: 更新情報つきの控え<読んだ配置>,
}

impl 配置の控え {
    pub(super) fn fromプロジェクトフォルダー(プロジェクトフォルダー: &プロジェクトフォルダー) -> Self {
        let パス = 人物定義のパス::ルートから組み立てる(プロジェクトフォルダー.ディレクトリ().clone());
        Self {
            ファイル: パス.人物のフォルダー().配置ファイル().clone(),
            控え: 更新情報つきの控え::default(),
        }
    }

    // @explain ファイルの更新情報が控えた更新情報と同じなら、控えた結果を返す。違えば読み直して控え直す。
    pub(super) fn read配置(&mut self) -> Arc<読んだ配置> {
        let 更新情報 = ファイルの更新情報::fromファイル(&self.ファイル);
        match self.控え.find同じ更新情報の値(&更新情報) {
            Some(控えた) => 控えた,
            None => self.控え.set更新情報と値(更新情報, 読んだ配置::fromファイル(&self.ファイル)),
        }
    }
}
