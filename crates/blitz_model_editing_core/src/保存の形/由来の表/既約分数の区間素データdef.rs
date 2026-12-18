//! @explain 既約分数の区間の保存の形。始まりと終わりの既約分数で持つ。

use serde::{Deserialize, Serialize};

use super::既約分数素データdef::既約分数素データ;
use crate::{モデルの値の確認Error, 既約分数の区間};

#[derive(Serialize, Deserialize)]
pub(crate) struct 既約分数の区間素データ {
    始まり: 既約分数素データ,
    終わり: 既約分数素データ,
}

impl 既約分数の区間素データ {
    pub(crate) fn from既約分数の区間(区間: 既約分数の区間) -> Self {
        Self {
            始まり: 既約分数素データ::from既約分数(区間.始まり()),
            終わり: 既約分数素データ::from既約分数(区間.終わり()),
        }
    }

    // @contract @explain 始まりが終わりより小さいかを確認して、既約分数の区間を作る(区間を作る関数は、小さくないとき panic するので、先に断る)。
    pub(crate) fn try_into既約分数の区間(self) -> Result<既約分数の区間, モデルの値の確認Error> {
        let 始まり = self.始まり.try_into既約分数()?;
        let 終わり = self.終わり.try_into既約分数()?;
        if 始まり >= 終わり {
            return Err(モデルの値の確認Error::既約分数の区間が逆順である);
        }
        Ok(既約分数の区間::from始まりと終わり(始まり, 終わり))
    }
}
