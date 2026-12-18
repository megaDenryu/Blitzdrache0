//! @explain 影の確認アセット(判断37)用の4x4白PNGの生成。床・遮蔽の両プリミティブが
//! 共有する単一のベースカラーマテリアルに使う。

use blitz_asset_compiler::動作確認のソースのパス;

use crate::try_画像を保存する;

const 一辺のピクセル数: u32 = 4;

/// @explain 影の検収のシーンの白い画像(純白)を書き出す。
pub(super) fn try_影の確認シーンの白画像を保存する(動作確認: &動作確認のソースのパス) -> Result<(), String> {
    let 画像 = image::RgbaImage::from_pixel(一辺のピクセル数, 一辺のピクセル数, image::Rgba([255, 255, 255, 255]));
    try_画像を保存する(動作確認.影のシーンの白(), &画像)
}
