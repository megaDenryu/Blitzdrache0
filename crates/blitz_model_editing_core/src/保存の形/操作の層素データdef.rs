//! 操作の層の保存の形。層の識別子と中身の組である。

use blitz_design::MEntity;
use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 操作の層の中身素データ, 由来の表の書き手, 読んだ由来の表};
use crate::{層の識別子, 操作の層};

#[derive(Serialize, Deserialize)]
pub(super) struct 操作の層素データ {
    識別子: u32,
    中身: 操作の層の中身素データ,
}

impl 操作の層素データ {
    pub(super) fn from操作の層(層: &操作の層, 書き手: &mut 由来の表の書き手) -> Self {
        Self {
            識別子: 層.識別子().番号(),
            中身: 操作の層の中身素データ::from操作の層の中身(層.中身(), 書き手),
        }
    }

    pub(super) fn try_into操作の層(self, 表: &読んだ由来の表) -> Result<操作の層, モデルの値の確認Error> {
        Ok(操作の層::from識別子と中身(層の識別子::from番号(self.識別子), self.中身.try_into操作の層の中身(表)?))
    }
}
