//! 警告の表示用の素データ: 場面の警告1件の通信の形。

use blitz_person_editing_core::場面の警告;
use serde::Serialize;

use crate::警告の種類の素データkind::警告の種類の素データKind;

/// 警告の表示用の素データとは、ブラウザへ送る、場面の警告1件の種類と、読んで分かる文と、警告が指す場面の番号(場面を指さない警告は null)のことである。
/// 場面の番号は、人物定義の場面の並びの0からの位置であり、コマンドの番号と同じ数え方である。文の中の場面の番号は1から数える。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 警告の表示用の素データ {
    種類: 警告の種類の素データKind,
    文: String,
    場面: Option<usize>,
}

impl 警告の表示用の素データ {
    pub(crate) fn from警告(警告: &場面の警告<'_>) -> Self {
        Self {
            種類: 警告の種類の素データKind::from警告(警告),
            文: 警告.to_string(),
            場面: Self::find警告が指す場面(警告),
        }
    }

    // 警告の場面番号(1から数える)を、0から数える位置へ直す。
    fn find警告が指す場面(警告: &場面の警告<'_>) -> Option<usize> {
        match 警告 {
            場面の警告::当たる場面の無い時点がある { .. } => None,
            場面の警告::選ばれない場面 { 場面番号, .. } | 場面の警告::会話が空なのに2回目の会話がある { 場面番号, .. } => Some(場面番号.saturating_sub(1)),
        }
    }
}
