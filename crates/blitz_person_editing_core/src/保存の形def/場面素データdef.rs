//! @explain @contract 会話の場面1件の保存の形。会話の行は `["話者", "文"]` の2要素の配列で書く。

use serde::{Deserialize, Serialize};

use super::{人物定義のreadError, 場面の条件素データ, 定義した区切り, 改行なしで書く};
use crate::{会話, 会話の場面, 会話の行, 場所の名前, 空でない文字列};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct 場面素データ {
    #[serde(rename = "条件")]
    条件: Option<場面の条件素データ>, // 書くときは必ず値を入れ、条件が無い場面も `{}` と書く。キーが無いことと null は、条件が無いこととして読む。
    #[serde(rename = "居場所", skip_serializing_if = "Option::is_none")]
    居場所: Option<String>,
    #[serde(rename = "様子", skip_serializing_if = "Option::is_none")]
    様子: Option<String>,
    #[serde(rename = "会話")]
    会話: Vec<改行なしで書く<(String, String)>>, // 会話の行1つを1行で書く。
    #[serde(rename = "2回目の会話", skip_serializing_if = "Option::is_none")]
    もう一度話すときの会話: Option<Vec<改行なしで書く<(String, String)>>>,
}

impl 場面素データ {
    pub(super) fn from会話の場面(場面: &会話の場面) -> Self {
        Self {
            条件: Some(場面の条件素データ::from場面の条件(場面.条件())),
            居場所: 場面.居場所().map(|居場所| 居場所.文字列().to_owned()),
            様子: 場面.様子().map(|様子| 様子.文字列().to_owned()),
            会話: Self::to会話の行list(場面.会話()),
            もう一度話すときの会話: 場面.もう一度話すときの会話().map(Self::to会話の行list),
        }
    }

    // @explain 場面の位置は、場面の配列の中の0から数えた位置であり、失敗した欄の名前に添える。
    pub(super) fn try_into会話の場面(self, 場面の位置: usize) -> Result<会話の場面, 人物定義のreadError> {
        let 欄の名前 = |欄: &str| format!("場面{}の{欄}", 場面の位置 + 1);
        let mut 場面 = 会話の場面::new(Self::try_行listから会話を作る(self.会話, &欄の名前("会話"))?);
        場面 = 場面.with条件(self.条件.unwrap_or_default().try_into場面の条件(場面の位置)?);
        if let Some(居場所) = self.居場所 {
            場面 = 場面.with居場所(場所の名前::try_new(居場所).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(定義した区切り::RPGの会話, 欄の名前("居場所"), 理由))?);
        }
        if let Some(様子) = self.様子 {
            場面 = 場面.with様子(空でない文字列::try_new(様子).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(定義した区切り::RPGの会話, 欄の名前("様子"), 理由))?);
        }
        if let Some(もう一度話すときの会話) = self.もう一度話すときの会話 {
            場面 = 場面.withもう一度話すときの会話(Self::try_行listから会話を作る(もう一度話すときの会話, &欄の名前("2回目の会話"))?);
        }
        Ok(場面)
    }

    fn to会話の行list(会話: &会話) -> Vec<改行なしで書く<(String, String)>> {
        会話.行list().iter().map(|行| 改行なしで書く::new((行.話者().文字列().to_owned(), 行.文().文字列().to_owned()))).collect()
    }

    // @explain 欄は、失敗の欄の名前に使う、会話の欄の名前である。
    fn try_行listから会話を作る(行list: Vec<改行なしで書く<(String, String)>>, 欄: &str) -> Result<会話, 人物定義のreadError> {
        let 行list = 行list
            .into_iter()
            .map(改行なしで書く::into値)
            .enumerate()
            .map(|(位置, (話者, 文))| -> Result<会話の行, 人物定義のreadError> {
                let 行の欄 = |名前: &str| format!("{欄}の{}行目の{名前}", 位置 + 1);
                let 話者 = 空でない文字列::try_new(話者).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(定義した区切り::RPGの会話, 行の欄("話者"), 理由))?;
                let 文 = 空でない文字列::try_new(文).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(定義した区切り::RPGの会話, 行の欄("文"), 理由))?;
                Ok(会話の行::new(話者, 文))
            })
            .collect::<Result<Vec<_>, 人物定義のreadError>>()?;
        Ok(会話::new(行list))
    }
}
