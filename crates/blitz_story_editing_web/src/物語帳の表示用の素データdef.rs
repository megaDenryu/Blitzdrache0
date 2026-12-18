//! @explain 物語帳の表示用の素データ: 物語帳から作る射影。ブラウザが物語編集のページを映すために受け取る通信の形である。

use blitz_story_editing_core::物語帳;
use serde::Serialize;

use crate::登場人物の表示用の素データdef::登場人物の表示用の素データ;
use crate::章の表示用の素データdef::章の表示用の素データ;

/// @explain @contract 物語帳の表示用の素データとは、ブラウザへ送る、物語帳の登場人物listと章listのことである。保存の改訂は出さない(この道具は照合に使わず、変えずに書き戻すだけである)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 物語帳の表示用の素データ {
    登場人物list: Vec<登場人物の表示用の素データ>,
    章list: Vec<章の表示用の素データ>,
}

impl 物語帳の表示用の素データ {
    pub(crate) fn from物語帳(物語帳: &物語帳) -> Self {
        Self {
            登場人物list: 物語帳.登場人物list().iter().map(登場人物の表示用の素データ::from登場人物).collect(),
            章list: 物語帳.章list().iter().map(章の表示用の素データ::from章).collect(),
        }
    }
}
