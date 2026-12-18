//! @explain 人物の一覧の表示用の素データ: プロジェクトの人物の一覧の通信の形。

use blitz_person_editing_core::人物の一覧;
use serde::Serialize;

use crate::一覧に載せた人物の表示用の素データdef::一覧に載せた人物の表示用の素データ;

/// @explain @purpose 人物の一覧の表示用の素データとは、ブラウザへ送る、プロジェクトの人物のフォルダーにある読めた人物の List(ファイルの相対パスの昇順)と、読めなかったファイルとフォルダーの件数のことである。つながりの相手を選ぶ候補に使う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 人物の一覧の表示用の素データ {
    人物list: Vec<一覧に載せた人物の表示用の素データ>,
    読めなかった件数: usize,
}

impl 人物の一覧の表示用の素データ {
    pub(crate) fn from一覧(一覧: &人物の一覧) -> Self {
        Self {
            人物list: 一覧.人物list().iter().map(一覧に載せた人物の表示用の素データ::from一覧に載せた人物).collect(),
            読めなかった件数: 一覧.読めなかった件数(),
        }
    }
}
