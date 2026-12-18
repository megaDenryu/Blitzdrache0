//! @explain 読んだ人物のファイル: フォルダーから読んだ、人物定義のファイル1つ。

use blitz_file::絶対ファイルパス;

use crate::{人物の識別子, 読んだ人物定義};

/// @proof @contract 読んだ人物のファイルとは、人物のフォルダーから読んだ1つのファイルのパスと、読んだ結果の組のことである。フォルダーの読み込みの途中だけで使う。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 読んだ人物のファイル {
    ファイル: 絶対ファイルパス,
    読んだ人物定義: 読んだ人物定義,
}

impl 読んだ人物のファイル {
    pub(crate) fn new(ファイル: 絶対ファイルパス, 読んだ人物定義: 読んだ人物定義) -> Self {
        Self { ファイル, 読んだ人物定義 }
    }

    pub(crate) fn ファイル(&self) -> &絶対ファイルパス {
        &self.ファイル
    }

    pub(crate) fn 読んだ人物定義(&self) -> &読んだ人物定義 {
        &self.読んだ人物定義
    }

    pub(crate) fn 識別子(&self) -> &人物の識別子 {
        self.読んだ人物定義.定義().識別子()
    }
}
