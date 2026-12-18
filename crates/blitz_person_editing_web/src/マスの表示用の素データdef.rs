//! @explain マスの表示用の素データ: 章と時間帯の表の、マス1つの通信の形。

use blitz_person_editing_core::時点ごとの場面の番号;
use serde::Serialize;

/// @explain @contract マスの表示用の素データとは、ブラウザへ送る、章と時間帯の表のマス1つの、章の番号と時間帯の番号(どちらも進行の定義の List での0からの位置)と、選ばれる場面の番号(無ければ null)と、合う場面の番号の全部(昇順)のことである。
/// 場面の番号は、人物定義の場面の List での0からの位置であり、コマンドの番号と同じ数え方である。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct マスの表示用の素データ {
    章: usize,
    時間帯: usize,
    選ばれる場面: Option<usize>,
    合う場面list: Vec<usize>,
}

impl マスの表示用の素データ {
    pub(crate) fn from時点ごとの場面の番号(番号: &時点ごとの場面の番号) -> Self {
        Self {
            章: 番号.時点().章().位置(),
            時間帯: 番号.時点().時間帯().位置(),
            選ばれる場面: 番号.選ばれる場面().map(|場面| 場面.位置()),
            合う場面list: 番号.合う場面list().iter().map(|場面| 場面.位置()).collect(),
        }
    }
}
