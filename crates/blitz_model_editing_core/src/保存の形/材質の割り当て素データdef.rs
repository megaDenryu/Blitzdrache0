//! @explain 材質の層の割り当て1件の保存の形。面の識別子を由来の表の番号で、材質の識別子を番号で持つ。

use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 由来の表の書き手, 読んだ由来の表};
use crate::{材質の割り当て, 材質の識別子};

#[derive(Serialize, Deserialize)]
pub(super) struct 材質の割り当て素データ {
    面: u32,
    材質: u32,
}

impl 材質の割り当て素データ {
    pub(super) fn from材質の割り当て(割り当て: &材質の割り当て, 書き手: &mut 由来の表の書き手) -> Self {
        Self {
            面: 書き手.面の番号(割り当て.面()),
            材質: 割り当て.材質().番号(),
        }
    }

    // @explain 面の番号が由来の表の面の行を指すことを確認して、材質の割り当てにする。
    pub(super) fn try_to材質の割り当て(&self, 表: &読んだ由来の表) -> Result<材質の割り当て, モデルの値の確認Error> {
        Ok(材質の割り当て::from面と材質(表.try_面の識別子(self.面)?, 材質の識別子::from番号(self.材質)))
    }
}
