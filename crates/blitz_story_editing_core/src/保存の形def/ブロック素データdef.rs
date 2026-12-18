//! @explain 保存の形のブロック1つ分。

use serde::{Deserialize, Serialize};

use super::ブロック内容素データ;
use crate::{ブロック, ブロック識別子, 物語帳の確認Error, 章識別子};

// @coupled 欄の名前と並び順は移植元の保存の形と同じである。変えると移植元のデータを読めなくなる。
#[derive(Serialize, Deserialize)]
pub(super) struct ブロック素データ {
    識別子: String,
    内容: ブロック内容素データ,
}

impl ブロック素データ {
    pub(super) fn fromブロック(ブロック: &ブロック) -> Self {
        Self {
            識別子: ブロック.識別子().文字列().to_string(),
            内容: ブロック内容素データ::fromブロックの中身(ブロック.中身()),
        }
    }

    // @contract 識別子が空なら、持ち主の章の識別子を添えて断る。
    pub(super) fn try_intoブロック(self, 章識別子: &章識別子) -> Result<ブロック, 物語帳の確認Error> {
        let 識別子 = ブロック識別子::try_new(self.識別子).map_err(|_| 物語帳の確認Error::ブロック識別子が空 { 章識別子: 章識別子.clone() })?;
        let 中身 = self.内容.try_intoブロックの中身(&識別子)?;
        Ok(ブロック::new(識別子, 中身))
    }
}
