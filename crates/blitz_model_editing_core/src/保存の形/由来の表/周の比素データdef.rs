//! @explain 周の比の保存の形。一周を1とした既約分数で持つ。

use serde::{Deserialize, Serialize};

use super::既約分数素データdef::既約分数素データ;
use crate::{モデルの値の確認Error, 周の比, 既約分数};

#[derive(Serialize, Deserialize)]
pub(crate) struct 周の比素データ {
    比: 既約分数素データ,
}

impl 周の比素データ {
    pub(crate) fn from周の比(比: 周の比) -> Self {
        Self {
            比: 既約分数素データ::from既約分数(比.既約分数()),
        }
    }

    // @contract @explain 1は0と同じ場所なので、値が1のものは周の比として断る。
    pub(crate) fn try_into周の比(self) -> Result<周の比, モデルの値の確認Error> {
        let 分数 = self.比.try_into既約分数()?;
        if 分数 == 既約分数::値1 {
            return Err(モデルの値の確認Error::周の比が範囲の外);
        }
        Ok(周の比::from既約分数(分数))
    }
}
