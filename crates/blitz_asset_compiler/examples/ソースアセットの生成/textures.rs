//! @purpose 動作確認用4x4単色PNGの生成: baseColor用(純青)と再読み込み判定用(純緑、波B用)。

use blitz_asset_compiler::動作確認のソースのパス;

use crate::try_画像を保存する;

const 一辺のピクセル数: u32 = 4;

/// @explain 板のベースカラー(純青)と代わりの板のベースカラー(純緑)を書き出す。
pub(super) fn try_quad用の単色画像2枚を保存する(動作確認: &動作確認のソースのパス) -> Result<(), String> {
    try_画像を保存する(動作確認.板のベースカラー(), &単色画像を作る(image::Rgba([0, 0, 255, 255])))?;
    try_画像を保存する(動作確認.代替板のベースカラー(), &単色画像を作る(image::Rgba([0, 255, 0, 255])))
}

fn 単色画像を作る(色: image::Rgba<u8>) -> image::RgbaImage {
    image::RgbaImage::from_pixel(一辺のピクセル数, 一辺のピクセル数, 色)
}
