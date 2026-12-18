//! @contract 散布のパネルは編集中のチャンクを知らない。層6がコマンドを作るときに渡す。

use blitz_chunk_editing_core::散布の位置の計算::散布の最小間隔;
use blitz_chunk_editing_core::{シーンのファイル, シーンのファイルCommand, シーンのファイルのコマンドの確認Error, ファイルの中の編集中のチャンク, 散布Command, 散布の確認Error};
use blitz_design::{MValueObject, M不変Data};

use crate::コマンドにするためのParameter;

#[derive(Debug, Clone, PartialEq)]
pub enum 散布のパネルが求める操作 {
    散布の最小間隔を変える(散布の最小間隔),
    /// @explain 散布の乱数の種を1つ進める(散布再ベイク)。
    散布の種を1つ進める,
}

impl M不変Data for 散布のパネルが求める操作 {}
impl MValueObject for 散布のパネルが求める操作 {}

impl 散布のパネルが求める操作 {
    pub(crate) fn try_intoシーンのファイルのコマンド(
        self, ファイル: &シーンのファイル, 材料: &コマンドにするためのParameter
    ) -> Result<シーンのファイルCommand, シーンのファイルのコマンドの確認Error> {
        let 編集中 = ファイルの中の編集中のチャンク::new(ファイル, 材料.編集中()).ok_or(散布の確認Error::範囲が世界の区画割りと違う)?;
        Ok(match self {
            Self::散布の最小間隔を変える(間隔) => 散布Command::最小間隔を変えるコマンドを作る(編集中, 間隔).into(),
            Self::散布の種を1つ進める => 散布Command::種を1つ進めるコマンドを作る(編集中).into(),
        })
    }
}
