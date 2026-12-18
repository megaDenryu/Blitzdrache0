//! @explain 既約分数の保存の形。約分した分子と分母を、整数で持つ。

use std::num::NonZeroU8;

use serde::{Deserialize, Serialize};

use crate::{モデルの値の確認Error, 既約分数};

#[derive(Serialize, Deserialize)]
pub(crate) struct 既約分数素データ {
    分子: u8,
    分母: u8,
}

impl 既約分数素データ {
    pub(crate) fn from既約分数(分数: 既約分数) -> Self {
        Self {
            分子: 分数.分子(), 分母: 分数.分母()
        }
    }

    // @contract @explain 分母が0でないか、分子が分母以下かを確認して、既約分数を作る。
    pub(crate) fn try_into既約分数(self) -> Result<既約分数, モデルの値の確認Error> {
        let 分母 = NonZeroU8::new(self.分母).ok_or(モデルの値の確認Error::既約分数の分母が0である)?;
        Ok(既約分数::try_from分子と分母(self.分子, 分母)?)
    }
}
