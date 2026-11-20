//! 手作業の箱の保存の形。箱の中の操作の列で持つ。

use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 由来の表の書き手, 箱の中の操作素データ, 読んだ由来の表};
use crate::手作業の箱;

#[derive(Serialize, Deserialize)]
pub(super) struct 手作業の箱素データ {
    操作list: Vec<箱の中の操作素データ>,
}

impl 手作業の箱素データ {
    pub(super) fn from手作業の箱(箱: &手作業の箱, 書き手: &mut 由来の表の書き手) -> Self {
        Self {
            操作list: 箱.操作list().iter().map(|操作| 箱の中の操作素データ::from箱の中の操作(操作, 書き手)).collect(),
        }
    }

    // 箱の中の操作の列を、値を確認しながら順に作る。箱の中の操作どうしに、箱を作る時点で確かめる条件は無い。
    pub(super) fn try_to手作業の箱(&self, 表: &読んだ由来の表) -> Result<手作業の箱, モデルの値の確認Error> {
        let 操作list = self.操作list.iter().map(|操作| 操作.try_to箱の中の操作(表)).collect::<Result<Vec<_>, _>>()?;
        Ok(手作業の箱::from操作list(操作list))
    }
}
