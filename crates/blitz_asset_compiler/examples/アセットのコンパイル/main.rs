//! @purpose `cargo xtask compile-assets`から呼ばれる実行時アセット生成器。
//! 1回の実行がベイクするのは1つのチャンク世界であり、出力ルートには1つのカタログと1つのチャンク目録が並ぶ。
//! この入口が担うのは起動引数の受け取りだけであり、ベイクする工程は`compilation`の実行時アセットのコンパイルが持つ。

mod arguments;
#[path = "テクスチャ格納の方式の引数.rs"]
mod テクスチャ格納の方式の引数;

use blitz_asset_compiler::実行時アセットのコンパイル;

fn main() {
    if let Err(エラー) = try_起動引数からコンパイルを実行する() {
        eprintln!("[compile_assets] {エラー}");
        std::process::exit(1);
    }
}

fn try_起動引数からコンパイルを実行する() -> Result<(), String> {
    let 全引数一覧: Vec<String> = std::env::args().skip(1).collect();
    let 指定 = arguments::try_引数一覧からベイクする世界の指定を読む(&全引数一覧)?;
    実行時アセットのコンパイル::try_fromベイクする世界の指定(指定)
        .and_then(実行時アセットのコンパイル::try_世界を焼く)
        .map_err(|エラー| エラー.to_string())
}
