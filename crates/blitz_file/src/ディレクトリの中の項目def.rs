//! @explain ディレクトリの中の項目: 絶対ディレクトリパスの中身を並べたときの1件。ディレクトリかファイルかを選択肢で持つ。

use std::path::PathBuf;

use super::絶対ディレクトリパスdef::絶対ディレクトリパス;
use super::絶対ファイルパスdef::絶対ファイルパス;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ディレクトリの中の項目 {
    ディレクトリ(絶対ディレクトリパス),
    ファイル(絶対ファイルパス),
}

impl ディレクトリの中の項目 {
    // @contract 注意: 渡すパスは、絶対ディレクトリパスの中身を読んだ入口のパスであり、絶対パスである。
    pub(crate) fn fromパスと種類(パス: PathBuf, ディレクトリか: bool) -> Self {
        if ディレクトリか {
            Self::ディレクトリ(絶対ディレクトリパス::from絶対のパス(パス))
        } else {
            Self::ファイル(絶対ファイルパス::from絶対のパス(パス))
        }
    }
}
