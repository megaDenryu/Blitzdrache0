//! @explain コマンドの指定: 起動引数が指した、どの実行時アセットで、どの章と時間帯を、どの出力の形で走らせるかの値。

use blitz_file::絶対ディレクトリパス;
use blitz_progress::{時間帯の名前, 章の名前};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum 出力の形 {
    人が読む文,
    Json,
}

pub(super) struct コマンドの指定 {
    pub(super) 実行時アセット: 絶対ディレクトリパス,
    pub(super) 章: 章の名前,
    pub(super) 時間帯: 時間帯の名前,
    pub(super) 出力: 出力の形,
}
