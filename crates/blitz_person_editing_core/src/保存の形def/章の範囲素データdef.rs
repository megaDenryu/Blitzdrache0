//! @explain 場面の条件の章の範囲の保存の形。

use blitz_progress::章の名前;
use serde::{Deserialize, Serialize};

use super::{人物定義のreadError, 定義した区切り};
use crate::章の範囲;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct 章の範囲素データ {
    #[serde(rename = "から", skip_serializing_if = "Option::is_none")]
    始まりの章: Option<String>,
    #[serde(rename = "まで", skip_serializing_if = "Option::is_none")]
    終わりの章: Option<String>,
}

impl 章の範囲素データ {
    // @explain @contract 両端とも省いた範囲は、章の指定を書かないことと同じなので、素データを作らない。
    pub(super) fn from章の範囲(範囲: &章の範囲) -> Option<Self> {
        if *範囲 == 章の範囲::default() {
            return None;
        }
        Some(Self {
            始まりの章: 範囲.始まりの章().map(|章| 章.文字列().to_owned()),
            終わりの章: 範囲.終わりの章().map(|章| 章.文字列().to_owned()),
        })
    }

    // @explain 場面の位置は、場面の配列の中の0から数えた位置であり、失敗した欄の名前に添える。
    pub(super) fn try_into章の範囲(self, 場面の位置: usize) -> Result<章の範囲, 人物定義のreadError> {
        let 欄の名前 = |欄: &str| format!("場面{}の条件の章の{欄}", 場面の位置 + 1);
        let mut 範囲 = 章の範囲::default();
        if let Some(始まりの章) = self.始まりの章 {
            範囲 = 範囲.with始まりの章(章の名前::try_new(始まりの章).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(定義した区切り::RPGの会話, 欄の名前("から"), 理由))?);
        }
        if let Some(終わりの章) = self.終わりの章 {
            範囲 = 範囲.with終わりの章(章の名前::try_new(終わりの章).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(定義した区切り::RPGの会話, 欄の名前("まで"), 理由))?);
        }
        Ok(範囲)
    }
}
