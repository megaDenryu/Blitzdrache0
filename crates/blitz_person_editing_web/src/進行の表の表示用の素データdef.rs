//! @explain 進行の表の表示用の素データ: 章と時間帯の表の通信の形。

use blitz_person_editing_core::{人物1人を進行に照らした結果, 読んだ進行の定義};
use serde::Serialize;

use crate::マスの表示用の素データdef::マスの表示用の素データ;
use crate::進行の定義の状態の素データdef::進行の定義の状態の素データ;

/// @explain @contract 進行の表の表示用の素データとは、ブラウザへ送る、進行の定義の状態と、章の名前の List と時間帯の名前の List(どちらも進行の定義の順)と、章と時間帯の組ごとのマスの List のことである。
/// マスは章が外側、その中で時間帯の順に並ぶ。進行の定義が無いときと読めなかったときは、章も時間帯もマスも空である。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 進行の表の表示用の素データ {
    状態: 進行の定義の状態の素データ,
    章の名前list: Vec<String>,
    時間帯の名前list: Vec<String>,
    マスlist: Vec<マスの表示用の素データ>,
}

impl 進行の表の表示用の素データ {
    pub(crate) fn from進行の定義と照らした結果(進行の定義: &読んだ進行の定義, 照らした結果: &人物1人を進行に照らした結果) -> Self {
        Self {
            状態: 進行の定義の状態の素データ::from状態(進行の定義.状態()),
            章の名前list: 照らした結果.章の名前list().iter().map(|章| 章.文字列().to_string()).collect(),
            時間帯の名前list: 照らした結果.時間帯の名前list().iter().map(|時間帯| 時間帯.文字列().to_string()).collect(),
            マスlist: 照らした結果.時点ごとの場面の番号list().iter().map(マスの表示用の素データ::from時点ごとの場面の番号).collect(),
        }
    }
}
