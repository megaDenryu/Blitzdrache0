//! @explain 会話の場面の条件の保存の形。

use blitz_progress::時間帯の名前;
use serde::{Deserialize, Serialize};

use super::{人物定義のreadError, 定義した区切り, 改行なしで書く, 章の範囲素データ};
use crate::場面の条件;

#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct 場面の条件素データ {
    #[serde(rename = "章", skip_serializing_if = "Option::is_none")]
    章: Option<改行なしで書く<章の範囲素データ>>, // 章の範囲を1行で書く。
    #[serde(rename = "時間帯", skip_serializing_if = "Option::is_none")]
    時間帯list: Option<改行なしで書く<Vec<String>>>, // 時間帯の名前を1行で書く。
}

impl 場面の条件素データ {
    // @explain どの進行にも合う条件は、欄を1つも持たない素データになり、`{}` と書かれる。
    pub(super) fn from場面の条件(条件: &場面の条件) -> Self {
        let 時間帯list = (!条件.時間帯list().is_empty()).then(|| 改行なしで書く::new(条件.時間帯list().iter().map(|時間帯| 時間帯.文字列().to_owned()).collect::<Vec<String>>()));
        Self {
            章: 章の範囲素データ::from章の範囲(条件.章()).map(改行なしで書く::new),
            時間帯list,
        }
    }

    // @explain 場面の位置は、場面の配列の中の0から数えた位置であり、失敗した欄の名前に添える。
    pub(super) fn try_into場面の条件(self, 場面の位置: usize) -> Result<場面の条件, 人物定義のreadError> {
        let 欄の名前 = format!("場面{}の条件の時間帯", 場面の位置 + 1);
        let 章 = match self.章 {
            Some(章) => 章.into値().try_into章の範囲(場面の位置)?,
            None => Default::default(),
        };
        let 時間帯list = match self.時間帯list.map(改行なしで書く::into値) {
            Some(時間帯list) if 時間帯list.is_empty() => return Err(人物定義のreadError::from区切りと欄と理由(定義した区切り::RPGの会話, 欄の名前, "時間帯は1件以上書く")),
            Some(時間帯list) => 時間帯list
                .into_iter()
                .map(|時間帯| 時間帯の名前::try_new(時間帯).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(定義した区切り::RPGの会話, 欄の名前.clone(), 理由)))
                .collect::<Result<Vec<_>, _>>()?,
            None => Vec::new(),
        };
        Ok(場面の条件::default().with章(章).with時間帯list(時間帯list))
    }
}
