//! @explain つながりの相手1件の保存の形。

use serde::{Deserialize, Serialize};

use super::{人物定義のreadError, 定義した区切り};
use crate::{つながりの相手, 人物の名前, 人物の識別子, 空でない文字列};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct つながりの相手素データ {
    #[serde(rename = "キャラのID")]
    キャラのid: String,
    #[serde(rename = "名前", skip_serializing_if = "Option::is_none")]
    名前: Option<String>,
    #[serde(rename = "関係", skip_serializing_if = "Option::is_none")]
    関係: Option<String>,
}

impl つながりの相手素データ {
    pub(super) fn fromつながりの相手(相手: &つながりの相手) -> Self {
        Self {
            キャラのid: 相手.識別子().文字列().to_owned(),
            名前: 相手.名前().map(|名前| 名前.文字列().to_owned()),
            関係: 相手.関係().map(|関係| 関係.文字列().to_owned()),
        }
    }

    // @explain 相手の位置は、つながりの配列の中の0から数えた位置であり、失敗した欄の名前に添える。
    pub(super) fn try_intoつながりの相手(self, 相手の位置: usize) -> Result<つながりの相手, 人物定義のreadError> {
        let 欄の名前 = |欄: &str| format!("相手{}の{欄}", 相手の位置 + 1);
        let 識別子 = 人物の識別子::try_new(self.キャラのid).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(定義した区切り::つながり, 欄の名前("キャラのID"), 理由))?;
        let mut 相手 = つながりの相手::new(識別子);
        if let Some(名前) = self.名前 {
            相手 = 相手.with名前(人物の名前::try_new(名前).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(定義した区切り::つながり, 欄の名前("名前"), 理由))?);
        }
        if let Some(関係) = self.関係 {
            相手 = 相手.with関係(空でない文字列::try_new(関係).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(定義した区切り::つながり, 欄の名前("関係"), 理由))?);
        }
        Ok(相手)
    }
}
