//! @explain 保存の形の章1つ分。

use serde::{Deserialize, Serialize};

use super::ブロック素データ;
use crate::{意図メモ, 本文, 物語帳の確認Error, 章, 章識別子, 表題};

// @contract @external 欄の名前と並び順は移植元の保存の形と同じである。変えると移植元のデータを読めなくなる。
#[derive(Serialize, Deserialize)]
pub(super) struct 章素データ {
    識別子: String,
    表題: String,
    意図メモ: String,
    本文: Vec<ブロック素データ>,
}

impl 章素データ {
    pub(super) fn from章(章: &章) -> Self {
        Self {
            識別子: 章.識別子().文字列().to_string(),
            表題: 章.表題().文字列().to_string(),
            意図メモ: 章.意図メモ().文字列().to_string(),
            本文: 章.本文().ブロックlist().iter().map(ブロック素データ::fromブロック).collect(),
        }
    }

    pub(super) fn try_into章(self) -> Result<章, 物語帳の確認Error> {
        let 表題 = 表題::new(self.表題);
        let 識別子 = 章識別子::try_new(self.識別子).map_err(|_| 物語帳の確認Error::章識別子が空 { 表題: 表題.clone() })?;
        let ブロックlist = self.本文.into_iter().map(|素ブロック| 素ブロック.try_intoブロック(&識別子)).collect::<Result<Vec<_>, _>>()?;
        Ok(章::new(識別子, 表題, 意図メモ::new(self.意図メモ), 本文::new(ブロックlist)))
    }
}
