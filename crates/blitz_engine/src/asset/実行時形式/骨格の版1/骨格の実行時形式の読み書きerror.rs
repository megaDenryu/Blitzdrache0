//! @explain 骨格の形式の違反と、共通ヘッダーや各要素の読み書きの失敗。

use crate::asset::{シーン内容の読み書きError, バイト列の読み書きError, 共通ヘッダーの読み書きError, 骨格の実行用の形の生成Error};

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum 骨格の実行時形式の読み書きError {
    #[error(transparent)]
    ヘッダー(#[from] 共通ヘッダーの読み書きError),
    #[error(transparent)]
    バイト列(#[from] バイト列の読み書きError),
    #[error("関節かクリップの読み書きに失敗した: {0}")]
    要素(#[from] シーン内容の読み書きError),
    #[error("骨格の実行用の形を構築できない: {0}")]
    骨格(#[from] 骨格の実行用の形の生成Error),
}
