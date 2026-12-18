//! @coupled 役割の型を、生成器へ渡す生の文字列へ写す変換。所有するのは値ごとの文字列だけであり、並べ方は親が持つ。
//!
//! 文字列は生成器側にも同じものがある。格納の方式は
//! `crates/blitz_asset_compiler/examples/アセットのコンパイル/テクスチャ格納の方式の引数.rs`が持ち、食い違えば生成器が
//! 「未知のテクスチャ格納の方式である」で失敗する。

use blitz_asset_compiler::テクスチャ格納の方式;

const 全てRGBA8の文字列: &str = "all_rgba8";
const ベースカラーのブロック圧縮の文字列: &str = "block_compressed_base_color";

pub(super) fn テクスチャ格納の方式の文字列(格納の方式: テクスチャ格納の方式) -> String {
    match 格納の方式 {
        テクスチャ格納の方式::全てRGBA8 => 全てRGBA8の文字列.to_string(),
        テクスチャ格納の方式::ベースカラーのブロック圧縮 => ベースカラーのブロック圧縮の文字列.to_string(),
    }
}
