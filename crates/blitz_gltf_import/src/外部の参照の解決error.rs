//! @explain 外部の参照の解決Error: buffer と画像の中身を、BIN の塊と data: の URI と外部の参照から取れなかった理由。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 外部の参照の解決Error {
    /// @contract URI が `data:` 以外の scheme を持つか、絶対パスで、外の場所を指す。
    #[error("外の場所(絶対パスや別スキーム)を指す参照は読まない: {参照の表記}")]
    外の場所を指す参照 {
        参照の表記: String,
    },
    #[error("参照の中身が渡されていない: {参照の表記}")]
    参照の中身が渡されていない {
        参照の表記: String,
    },
    /// @explain URI の `%` の符号化を戻せない。
    #[error("参照の表記を読めない: {参照の表記}")]
    参照の表記を読めない {
        参照の表記: String,
    },
    /// @contract buffer の中身が、宣言された長さより短い。
    #[error("buffer {buffer番号} の中身が宣言された長さより短い(宣言は{宣言した長さ}バイト、実際は{実際の長さ}バイト)")]
    バッファの中身が短い {
        buffer番号: usize,
        宣言した長さ: usize,
        実際の長さ: usize,
    },
    /// @contract buffer が GLB の BIN の塊を指すが、BIN の塊が無い。
    #[error("buffer {buffer番号} は BIN の塊を指すが、ファイルに BIN の塊が無い")]
    BINの塊が無い {
        buffer番号: usize,
    },
    #[error("{参照元} の data: の URI を読めない: {理由}")]
    データURIを読めない {
        /// @explain URI を持つもの(buffer か画像)の呼び名。
        参照元: String,
        理由: String,
    },
    /// @contract 画像が指す bufferView の区間が、buffer の外にある。
    #[error("画像「{画像名}」の bufferView の区間が buffer の外にある")]
    画像の区間がbufferの外 {
        画像名: String,
    },
}

impl M不変Data for 外部の参照の解決Error {}
impl MValueObject for 外部の参照の解決Error {}
