//! @explain 変える手1件の保存の形。

use serde::{Deserialize, Serialize};

use super::{人物定義のreadError, 定義した区切り};
use crate::{変える手, 変える手Kind, 空でない文字列};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct 変える手素データ {
    #[serde(rename = "手")]
    手の名前: String,
    #[serde(rename = "中身")]
    中身: String,
}

impl 変える手素データ {
    pub(super) fn from変える手(手: &変える手) -> Self {
        Self {
            手の名前: 手.種類().名前().to_owned(),
            中身: 手.中身().文字列().to_owned(),
        }
    }

    // @explain 手の位置は、変える手の配列の中の0から数えた位置であり、失敗した欄の名前に添える。
    pub(super) fn try_into変える手(self, 手の位置: usize) -> Result<変える手, 人物定義のreadError> {
        let 欄の名前 = |欄: &str| format!("動機の変える手{}の{欄}", 手の位置 + 1);
        let 種類 = 変える手Kind::find名前が一致する種類(&self.手の名前).ok_or_else(|| {
            let 選べる手の名前 = 変える手Kind::全部.map(変える手Kind::名前).join("・");
            人物定義のreadError::from区切りと欄と理由(定義した区切り::プロフィール, 欄の名前("手"), format!("「{}」は手の名前でない。{選べる手の名前}のどれかを書く", self.手の名前))
        })?;
        let 中身 = 空でない文字列::try_new(self.中身).map_err(|理由| 人物定義のreadError::from区切りと欄と理由(定義した区切り::プロフィール, 欄の名前("中身"), 理由))?;
        Ok(変える手::new(種類, 中身))
    }
}
