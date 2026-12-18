//! @explain @purpose 画像のバイト列をRGBA8へ復号できなかった失敗。
//!
//! glTFの読み取りと地表層の焼きが別々の失敗の語彙を持ち、どちらの語彙にも属さない「画像として読めなかった」をここで表す。
//! `image::ImageError` は私有のフィールドで運び、画像の型を公開の形へ出さない。

use thiserror::Error;

#[derive(Debug, Error)]
#[error("画像のバイト列をRGBA8へ復号できない: {0}")]
pub struct 画像の復号Error(#[source] image::ImageError);

impl 画像の復号Error {
    pub(crate) fn from復号の原因(原因: image::ImageError) -> Self {
        Self(原因)
    }
}
