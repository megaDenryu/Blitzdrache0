//! @explain コマンドの指定: 起動引数が指した、どのコマンドを、どのプロジェクトのどの人物へ、どの出力の形で走らせるかの値。

use blitz_file::絶対ディレクトリパス;
use blitz_person_editing_core::人物の識別子;
use blitz_progress::{時間帯の名前, 章の名前};

use crate::コマンド名::コマンド名;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum 出力の形 {
    人が読む文,
    Json,
}

/// @explain 共通の指定とは、4つのコマンドが共通で受け取る、プロジェクトフォルダーと出力の形と人物の絞り込みの組のことである。
pub(super) struct 共通の指定 {
    pub(super) プロジェクト: 絶対ディレクトリパス,
    pub(super) 出力: 出力の形,
    pub(super) 人物: Option<人物の識別子>,
}

pub(super) enum コマンドの指定 {
    検査(共通の指定),
    判定 { 共通: 共通の指定, 章: 章の名前, 時間帯: 時間帯の名前 },
    場面の表(共通の指定),
    台詞の一覧(共通の指定),
}

impl コマンドの指定 {
    pub(super) fn コマンド(&self) -> コマンド名 {
        match self {
            Self::検査(_) => コマンド名::検査,
            Self::判定 { .. } => コマンド名::判定,
            Self::場面の表(_) => コマンド名::場面の表,
            Self::台詞の一覧(_) => コマンド名::台詞の一覧,
        }
    }

    pub(super) fn 共通(&self) -> &共通の指定 {
        match self {
            Self::検査(共通) | Self::場面の表(共通) | Self::台詞の一覧(共通) | Self::判定 { 共通, .. } => 共通,
        }
    }
}
