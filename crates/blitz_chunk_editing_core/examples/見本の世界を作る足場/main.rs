//! 書き捨ての足場(#513)。人物の見本の配置が指すチャンクを含む、平らな世界のファイルを、引数で渡したパスへ保存する。
//! 使い方: `cargo run -p blitz_chunk_editing_core --example 見本の世界を作る足場 -- <保存先の.blitzchunk>`
//! 終了コードは、0 が保存できた、1 が保存できなかった、2 が引数の誤りである。

use std::process::ExitCode;

use blitz_chunk_editing_core::世界のファイル;
use blitz_editor_core::{保存できるファイル, 保存先, 絶対ファイルパス};

fn main() -> ExitCode {
    let 引数list: Vec<String> = std::env::args().skip(1).collect();
    let [保存先の文字列] = 引数list.as_slice() else {
        eprintln!("使い方: 見本の世界を作る足場 <保存先の.blitzchunk>");
        return ExitCode::from(2);
    };
    let 保存先のパス = match 絶対ファイルパス::try_from起動引数(保存先の文字列.clone()) {
        Ok(パス) => パス,
        Err(エラー) => {
            eprintln!("保存先が絶対のパスにならない: {エラー}");
            return ExitCode::from(2);
        }
    };
    let 世界 = 世界のファイル::default();
    match 保存先::new(保存先のパス).try_write保存の内容(&世界.to保存の内容()) {
        Ok(()) => {
            println!("見本の世界を保存した: {保存先の文字列}");
            ExitCode::SUCCESS
        }
        Err(エラー) => {
            eprintln!("保存できなかった: {エラー}");
            ExitCode::FAILURE
        }
    }
}
