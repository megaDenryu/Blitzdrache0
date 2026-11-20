//! 骨格の保存の形。骨の列(深さ優先の先行順)と、次に発行する骨の識別子を持つ。

use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 骨素データ};
use crate::{骨の識別子, 骨格};

#[derive(Serialize, Deserialize)]
pub(super) struct 骨格素データ {
    骨list: Vec<骨素データ>,
    次に発行する骨の識別子: u32,
}

impl 骨格素データ {
    pub(super) fn from骨格(骨格: &骨格) -> Self {
        Self {
            骨list: 骨格.骨list().iter().map(骨素データ::from骨).collect(),
            次に発行する骨の識別子: 骨格.次に発行する骨の識別子().番号(),
        }
    }

    // 骨を1本ずつ確認して作り、骨格の不変条件(識別子・親・並び・上限)を確かめて骨格を作る。
    pub(super) fn try_to骨格(&self) -> Result<骨格, モデルの値の確認Error> {
        let 骨list = self.骨list.iter().map(骨素データ::try_to骨).collect::<Result<Vec<_>, _>>()?;
        Ok(骨格::try_from骨listと次に発行する骨の識別子(骨list, 骨の識別子::from番号(self.次に発行する骨の識別子))?)
    }
}
