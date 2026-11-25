//! 画像の復号: PNG か JPEG のバイト列を解析して、向きを当てた行順の画素を作る計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): バイト列を受けて行順の画素を返す1つの計算であり、外部のクレート `image` を呼ぶのはこのファイルだけである。区画に切るのは `画像def.rs` が行う。
//! 寸法は、復号の前にファイルの頭だけを読んで確かめる。復号した後に確かめると、20000 四方の PNG を選んだとき、断る前に約 1.6 GB を確保するためである。EXIF の向きは、復号した後に当てる(境目の契約の設計の判断12)。

use std::io::Cursor;

use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};

use super::{画像の復号Error, 画像の寸法, 行順の画素};

// バイト列の形式を判定し、頭から読んだ寸法を確かめてから復号し、EXIF の向きを当てた行順の画素を返す。
// 向きを当てると幅と高さが入れ替わることがあるが、寸法の上限は幅と高さで同じなので、頭の寸法が上限に収まれば当てた後の寸法も収まる。
pub(super) fn try_parse符号化したバイト列(バイト列: &[u8]) -> Result<行順の画素, 画像の復号Error> {
    let 形式 = try_画像の形式を判定する(バイト列)?;
    let mut 復号器 = ImageReader::with_format(Cursor::new(バイト列), 形式).into_decoder().map_err(to画像の復号error)?;
    let (頭の幅, 頭の高さ) = 復号器.dimensions();
    画像の寸法::default().try_with幅(頭の幅)?.try_with高さ(頭の高さ)?;
    let 向き = 復号器.orientation().map_err(to画像の復号error)?;
    let mut 復号した画像 = DynamicImage::from_decoder(復号器).map_err(to画像の復号error)?;
    復号した画像.apply_orientation(向き);
    let 画素 = 復号した画像.into_rgba8();
    let 寸法 = 画像の寸法::default().try_with幅(画素.width())?.try_with高さ(画素.height())?;
    Ok(行順の画素::from寸法と画素(寸法, 画素.into_raw()))
}

// バイト列の頭から形式を判定する。PNG と JPEG のどちらでもなければ断る。
fn try_画像の形式を判定する(バイト列: &[u8]) -> Result<ImageFormat, 画像の復号Error> {
    let 読み手 = ImageReader::new(Cursor::new(バイト列)).with_guessed_format().map_err(|理由| 画像の復号Error::復号に失敗した { 理由: 理由.to_string() })?;
    match 読み手.format() {
        Some(形式 @ (ImageFormat::Png | ImageFormat::Jpeg)) => Ok(形式),
        _ => Err(画像の復号Error::PNGでもJPEGでもない),
    }
}

fn to画像の復号error(理由: image::ImageError) -> 画像の復号Error {
    画像の復号Error::復号に失敗した { 理由: 理由.to_string() }
}
