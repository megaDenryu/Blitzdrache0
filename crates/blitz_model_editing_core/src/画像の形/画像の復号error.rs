//! @explain 画像の復号Error: 取り込むファイルのバイト列を、画像へ復号できない理由。

use blitz_design::{MValueObject, M不変Data};

use super::画像の寸法の生成Error;

/// @explain 画像の復号Errorとは、取り込むファイルのバイト列を画像へ復号できない理由のことである。利用者がお知らせ欄で読む。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 画像の復号Error {
    /// @explain バイト列の先頭が、PNG と JPEG のどちらの形式でもない。
    #[error("画像の形式が PNG でも JPEG でもないので取り込めない")]
    PNGでもJPEGでもない,
    /// @explain @contract ヘッダから読んだ寸法が、画像の寸法の範囲の外である。復号はしていない。
    #[error("取り込めない寸法の画像である: {0}")]
    寸法が範囲の外(#[from] 画像の寸法の生成Error),
    /// @explain ヘッダか画素のデータが壊れていて復号できない。
    #[error("画像を復号できない: {理由}")]
    復号に失敗した {
        /// @explain 復号ライブラリが返したエラーメッセージ。
        理由: String,
    },
}

impl M不変Data for 画像の復号Error {}
impl MValueObject for 画像の復号Error {}
