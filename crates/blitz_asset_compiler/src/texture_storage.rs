//! テクスチャの格納形式への符号化。BC1のブロック圧縮と、オフラインで焼く縮小段の生成を持つ。
//! どちらもGPUに1度も触れない純関数の層であり、実行時形式への配線は持たない。
//! 参照: `_doc/設計/テクスチャのブロック圧縮と縮小段生成.md`

mod block_compression;
mod level_pixels;
mod mip_chain;
mod pixel_color;
#[path = "texture_storage/テクスチャ格納の方式の定義.rs"]
mod テクスチャ格納の方式の定義;
#[path = "texture_storage/格納の方式に従う焼き込み.rs"]
mod 格納の方式に従う焼き込み;

#[cfg(test)]
mod all_levels_tests;
#[cfg(test)]
#[path = "texture_storage/格納の方式に従う焼き込みの試験.rs"]
mod 格納の方式に従う焼き込みの試験;

use blitz_engine::テクスチャデータ;

use crate::error::アセットのコンパイルError;

pub use block_compression::try_rgba8の縮小段をbc1のバイト列へ符号化する;
pub use mip_chain::{try_calc_srgbの色としての縮小段の連なり, try_srgbの色として縦横を半分に縮める};
pub use テクスチャ格納の方式の定義::{テクスチャ格納の方式, 材質テクスチャ役割};
pub use 格納の方式に従う焼き込み::try_テクスチャ格納の方式と役割に従って原寸を格納済みテクスチャへ焼く;

/// 原寸のsRGBの色から全ての縮小段を焼き、段0から順に各段をBC1のバイト列へ符号化する。
/// ブロック圧縮の格納は全段をファイルが持つため、実行時の縮小段の生成を1度も通らない。
pub fn try_srgbの色の全段をbc1のバイト列へ符号化する(原寸: &テクスチャデータ) -> Result<Vec<Vec<u8>>, アセットのコンパイルError> {
    try_calc_srgbの色としての縮小段の連なり(原寸)?.iter().map(try_rgba8の縮小段をbc1のバイト列へ符号化する).collect()
}
