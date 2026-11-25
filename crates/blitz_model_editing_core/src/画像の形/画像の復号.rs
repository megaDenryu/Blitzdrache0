//! 画像の復号: PNG か JPEG のバイト列から、寸法と、行順に並べた RGBA8 の画素を作る計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): バイト列を受けて寸法と画素を返す1つの計算であり、外部のクレート `image` を呼ぶのはこのファイルだけである。区画に切るのは `画像def.rs` が行う。
//! 寸法は、復号の前にファイルの頭だけを読んで確かめる。復号した後に確かめると、20000 四方の PNG を選んだとき、断る前に約 1.6 GB を確保するためである(境目の契約の設計の判断12)。

use std::io::Cursor;

use image::{ImageFormat, ImageReader, Limits};

use super::{画像の復号Error, 画像の寸法};

// バイト列の形式を判別し、頭から読んだ寸法を確かめてから復号し、寸法と行順の RGBA8 の画素を返す。
pub(super) fn try_calc復号した寸法と画素(バイト列: &[u8]) -> Result<(画像の寸法, Vec<u8>), 画像の復号Error> {
    let 形式 = try_calc判別した形式(バイト列)?;
    let (幅, 高さ) = ImageReader::with_format(Cursor::new(バイト列), 形式).into_dimensions().map_err(to復号の失敗)?;
    let 寸法 = 画像の寸法::default().try_with幅(幅)?.try_with高さ(高さ)?;
    let mut 読み手 = ImageReader::with_format(Cursor::new(バイト列), 形式);
    let mut 上限 = Limits::default();
    上限.max_image_width = Some(u32::from(画像の寸法::辺の上限));
    上限.max_image_height = Some(u32::from(画像の寸法::辺の上限));
    読み手.limits(上限);
    let 画素 = 読み手.decode().map_err(to復号の失敗)?.into_rgba8();
    if (画素.width(), 画素.height()) != (幅, 高さ) {
        return Err(画像の復号Error::復号に失敗した {
            理由: format!("頭の寸法{幅}×{高さ}と、復号した寸法{}×{}が違う", 画素.width(), 画素.height()),
        });
    }
    Ok((寸法, 画素.into_raw()))
}

// バイト列の頭から形式を判別する。PNG と JPEG のどちらでもなければ断る。
fn try_calc判別した形式(バイト列: &[u8]) -> Result<ImageFormat, 画像の復号Error> {
    let 読み手 = ImageReader::new(Cursor::new(バイト列)).with_guessed_format().map_err(|理由| 画像の復号Error::復号に失敗した { 理由: 理由.to_string() })?;
    match 読み手.format() {
        Some(形式 @ (ImageFormat::Png | ImageFormat::Jpeg)) => Ok(形式),
        _ => Err(画像の復号Error::PNGでもJPEGでもない),
    }
}

fn to復号の失敗(理由: image::ImageError) -> 画像の復号Error {
    画像の復号Error::復号に失敗した { 理由: 理由.to_string() }
}
