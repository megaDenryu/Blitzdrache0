//! @explain つながりの相手の表示用の素データ: 人物のつながりの相手1件の通信の形。

use blitz_person_editing_core::{つながりの相手, 人物の一覧};
use serde::Serialize;

/// @explain @contract つながりの相手の表示用の素データとは、ブラウザへ送る、つながりの相手1件のキャラのIDと名前の控えと関係と、相手の今の名前のことである。
/// 相手の今の名前は、人物の一覧にその相手のキャラのIDの人物がいればその名前であり、いなければ null である。同じキャラのIDの人物が複数いるときは、相対パスの昇順の先頭の人物の名前である。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct つながりの相手の表示用の素データ {
    識別子: String,
    名前の控え: Option<String>,
    関係: Option<String>,
    今の名前: Option<String>,
}

impl つながりの相手の表示用の素データ {
    pub(crate) fn from相手(相手: &つながりの相手, 一覧: &人物の一覧) -> Self {
        Self {
            識別子: 相手.識別子().文字列().to_string(),
            名前の控え: 相手.名前().map(|名前| 名前.文字列().to_string()),
            関係: 相手.関係().map(|関係| 関係.文字列().to_string()),
            今の名前: 一覧.iter同じ識別子の人物(相手.識別子()).next().map(|人物| 人物.名前().文字列().to_string()),
        }
    }
}
