//! @explain 保存の形の登場人物1人分。

use serde::{Deserialize, Serialize};

use crate::{物語帳の確認Error, 登場人物, 登場人物名, 登場人物識別子};

// @coupled 欄の名前と並び順は移植元の保存の形と同じである。変えると移植元のデータを読めなくなる。
#[derive(Serialize, Deserialize)]
pub(super) struct 登場人物素データ {
    識別子: String,
    名前: String,
}

impl 登場人物素データ {
    pub(super) fn from登場人物(人物: &登場人物) -> Self {
        Self {
            識別子: 人物.識別子().文字列().to_string(),
            名前: 人物.名前().文字列().to_string(),
        }
    }

    pub(super) fn try_into登場人物(self) -> Result<登場人物, 物語帳の確認Error> {
        let 名前 = 登場人物名::new(self.名前);
        let 識別子 = 登場人物識別子::try_new(self.識別子).map_err(|_| 物語帳の確認Error::登場人物識別子が空 { 名前: 名前.clone() })?;
        Ok(登場人物::new(識別子, 名前))
    }
}
