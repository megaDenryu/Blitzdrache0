//! 外部の参照の解決Error: buffer と画像の中身を、BIN の塊と data: の URI と外部の参照から取れなかった理由。

use blitz_design::{MValueObject, M不変Data};

/// 外部の参照の解決Errorとは、buffer と画像の中身を取れなかった理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 外部の参照の解決Error {
    /// URI が `data:` 以外の scheme を持つか、絶対パスで、外の場所を指す。
    #[error("外の場所(絶対パスや別スキーム)を指す参照は読まない: {参照の表記}")]
    外の場所を指す参照 {
        /// glTF に書かれた URI。
        参照の表記: String,
    },
    /// 参照の中身の表に、参照が無い。
    #[error("参照の中身が渡されていない: {参照の表記}")]
    参照の中身が渡されていない {
        /// glTF に書かれた URI。
        参照の表記: String,
    },
    /// URI の `%` の符号化を戻せない。
    #[error("参照の表記を読めない: {参照の表記}")]
    参照の表記を読めない {
        /// glTF に書かれた URI。
        参照の表記: String,
    },
    /// buffer の中身が、宣言された長さより短い。
    #[error("buffer {buffer番号} の中身が宣言された長さより短い(宣言は{宣言した長さ}バイト、実際は{実際の長さ}バイト)")]
    バッファの中身が短い {
        /// glTF の buffer の番号。
        buffer番号: usize,
        /// glTF が宣言した長さ。
        宣言した長さ: usize,
        /// 実際の長さ。
        実際の長さ: usize,
    },
    /// buffer が GLB の BIN の塊を指すが、BIN の塊が無い。
    #[error("buffer {buffer番号} は BIN の塊を指すが、ファイルに BIN の塊が無い")]
    BINの塊が無い {
        /// glTF の buffer の番号。
        buffer番号: usize,
    },
    /// `data:` の URI を読めない。
    #[error("{参照元} の data: の URI を読めない: {理由}")]
    データURIを読めない {
        /// URI を持つもの(buffer か画像)の呼び名。
        参照元: String,
        /// 読めなかった理由。
        理由: String,
    },
    /// 画像が指す bufferView の区間が、buffer の外にある。
    #[error("画像「{画像名}」の bufferView の区間が buffer の外にある")]
    画像の区間がbufferの外 {
        /// 画像の名前。
        画像名: String,
    },
}

impl M不変Data for 外部の参照の解決Error {}
impl MValueObject for 外部の参照の解決Error {}
