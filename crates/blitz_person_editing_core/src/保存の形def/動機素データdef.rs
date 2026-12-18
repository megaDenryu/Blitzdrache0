//! @explain 動機の保存の形。プロフィールの欄 `動機` の中身である。

use serde::{Deserialize, Serialize};

use super::{人物定義のreadError, 変える手素データ, 定義した区切り, 改行なしで書く};
use crate::{動機, 空でない文字列};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct 動機素データ {
    #[serde(rename = "核")]
    核: String,
    #[serde(rename = "変える手", default, skip_serializing_if = "Vec::is_empty")]
    変える手list: Vec<改行なしで書く<変える手素データ>>, // 変える手1件を1行で書く。
}

impl 動機素データ {
    pub(super) fn from動機(動機: &動機) -> Self {
        Self {
            核: 動機.核().文字列().to_owned(),
            変える手list: 動機.変える手list().iter().map(|手| 改行なしで書く::new(変える手素データ::from変える手(手))).collect(),
        }
    }

    pub(super) fn try_into動機(self) -> Result<動機, 人物定義のreadError> {
        let 核 = 空でない文字列::try_new(self.核).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(定義した区切り::プロフィール, "動機の核", 理由))?;
        let 変える手list = self.変える手list.into_iter().enumerate().map(|(位置, 手)| 手.into値().try_into変える手(位置)).collect::<Result<Vec<_>, _>>()?;
        動機::try_new(核, 変える手list).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(定義した区切り::プロフィール, "動機の変える手", 理由))
    }
}
