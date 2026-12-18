//! @explain 要素の生成操作の保存の形。層の識別子と、手動編集の層の中の操作の番号で持つ。

use serde::{Deserialize, Serialize};

use crate::{モデルの値の確認Error, 層の識別子, 箱の中の操作の番号, 要素の生成操作};

#[derive(Serialize, Deserialize)]
pub(crate) struct 生成操作素データ {
    層: u32,
    箱の中の操作: Option<u32>,
}

impl 生成操作素データ {
    pub(crate) fn from要素の生成操作(生成操作: 要素の生成操作) -> Self {
        Self {
            層: 生成操作.層().番号(),
            箱の中の操作: 生成操作
                .箱の中の操作の番号()
                .map(|番号| u32::try_from(番号.番号()).unwrap_or_else(|理由| panic!("箱の中の操作の番号は u32 に収まる(40億を超える操作の列はメモリに載らないので、収まらなかったのはバグである): {理由}"))),
        }
    }

    pub(crate) fn try_into要素の生成操作(self) -> Result<要素の生成操作, モデルの値の確認Error> {
        let 層 = 層の識別子::from番号(self.層);
        match self.箱の中の操作 {
            None => Ok(要素の生成操作::from層(層)),
            Some(番号) => {
                let 番号 = usize::try_from(番号).map_err(|_| モデルの値の確認Error::箱の中の操作の番号が大きすぎる { 番号 })?;
                Ok(要素の生成操作::from箱の中の操作(層, 箱の中の操作の番号::from番号(番号)))
            }
        }
    }
}
