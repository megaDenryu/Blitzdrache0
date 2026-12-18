//! @explain プレハブの形式の違反と、共通ヘッダーや各要素の読み書きの失敗。

use crate::asset::{シーン内容の読み書きError, バイト列の読み書きError, プレハブの生成Error, 共通ヘッダーの読み書きError};

/// @explain プレハブの実行時形式の読み書きErrorとは、共通ヘッダーの読み書き、内容の読み書き、プレハブの構築に失敗した理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum プレハブの実行時形式の読み書きError {
    #[error(transparent)]
    ヘッダー(#[from] 共通ヘッダーの読み書きError),
    #[error(transparent)]
    バイト列(#[from] バイト列の読み書きError),
    #[error("プレハブを構築できない: {0}")]
    プレハブ(#[from] プレハブの生成Error),
    #[error("メッシュ・材質・行列の読み書きに失敗した: {0}")]
    要素(#[from] シーン内容の読み書きError),
    /// @explain テクスチャの表の項目に、有無の「無し」が書かれている。
    #[error("テクスチャの表の項目にテクスチャがない")]
    テクスチャ表の項目にテクスチャが無い,
    #[error("描く物の判別値 {0} に対応していない")]
    未知の描く物(u8),
}
