//! @purpose 画像のバイト列をRGBA8へ復号する共通の工程。glTFが埋め込んだ画像と、地表層のタイルとして単独で置かれた
//! 画像ファイルの両方がこの1つを通る。
//!
//! 復号の失敗の型 `画像の復号Error` は、glTFの読み取りと地表層の焼きの両方の失敗の語彙から読まれるため `error` が持つ。

use blitz_engine::テクスチャデータ;

use crate::error::画像の復号Error;

pub(crate) fn try_画像のバイト列をrgba8へ復号する(バイト列: &[u8]) -> Result<テクスチャデータ, 画像の復号Error> {
    let 復号画像 = image::load_from_memory(バイト列).map_err(画像の復号Error::from復号の原因)?.into_rgba8();
    let (幅, 高さ) = 復号画像.dimensions();
    Ok(テクスチャデータ { 幅, 高さ, rgba8: 復号画像.into_raw() })
}
