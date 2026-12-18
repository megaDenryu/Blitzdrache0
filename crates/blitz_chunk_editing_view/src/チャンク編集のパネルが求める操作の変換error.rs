//! @explain @purpose @contract チャンク編集のパネルが求める操作の変換Error: パネルが求める操作を世界のファイルのコマンドへ変換できない理由。画面はこの文をお知らせ欄へ出し、履歴に積まない。

use blitz_chunk_editing_core::世界のファイルのコマンドの確認Error;
use blitz_design::{MValueObject, M不変Data};

use crate::世界の木へ置く位置の計算Error;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum チャンク編集のパネルが求める操作の変換Error {
    #[error(transparent)]
    散布の操作(#[from] 世界のファイルのコマンドの確認Error),
    #[error(transparent)]
    世界の木へ置く位置(#[from] 世界の木へ置く位置の計算Error),
}

impl M不変Data for チャンク編集のパネルが求める操作の変換Error {}
impl MValueObject for チャンク編集のパネルが求める操作の変換Error {}
