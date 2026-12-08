//! 場面の条件の章の範囲の保存の形。

use serde::{Deserialize, Serialize};

use super::{人物定義のreadError, 定義した区切り};
use crate::{章の名前, 章の範囲};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct 章の範囲素データ {
    #[serde(rename = "から", skip_serializing_if = "Option::is_none")]
    から: Option<String>,
    #[serde(rename = "まで", skip_serializing_if = "Option::is_none")]
    まで: Option<String>,
}

impl 章の範囲素データ {
    // 両端とも省いた範囲は、章の指定を書かないことと同じなので、素データを作らない。
    pub(super) fn from章の範囲(範囲: &章の範囲) -> Option<Self> {
        if *範囲 == 章の範囲::default() {
            return None;
        }
        Some(Self { から: 範囲.から().map(|章| 章.文字列().to_owned()), まで: 範囲.まで().map(|章| 章.文字列().to_owned()) })
    }

    // 場面の位置は、場面の並びの0から数えた位置であり、失敗の欄の名前に添える。
    pub(super) fn try_into章の範囲(self, 場面の位置: usize) -> Result<章の範囲, 人物定義のreadError> {
        let 欄の名前 = |欄: &str| format!("場面{}の条件の章の{欄}", 場面の位置 + 1);
        let mut 範囲 = 章の範囲::default();
        if let Some(から) = self.から {
            範囲 = 範囲.withから(章の名前::try_new(から).map_err(|理由| 人物定義のreadError::from欄の値の失敗(定義した区切り::RPGの会話, 欄の名前("から"), 理由))?);
        }
        if let Some(まで) = self.まで {
            範囲 = 範囲.withまで(章の名前::try_new(まで).map_err(|理由| 人物定義のreadError::from欄の値の失敗(定義した区切り::RPGの会話, 欄の名前("まで"), 理由))?);
        }
        Ok(範囲)
    }
}
