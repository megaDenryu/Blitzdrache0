//! @explain @contract @see 目録を書き出す実行ファイル。ゲームのクレート(`blitz_game_rules`)が公開する目録に載せる型の一覧を目録にし、引数で指定したプロジェクトフォルダーの作業フォルダー(`.blitz/`)の中の目録のファイルへ書く。作業フォルダーが無ければ作る。
//!
//! 走らせ方は `cargo run -p blitz_game_catalog_export --features editor -- <プロジェクトフォルダー>` である(説明書 `_doc/設計/ネイティブ版エディターの使い方.md` の「2.18 ゲームオブジェクトのインスペクター」)。feature editor を付けないと、cargo はこの実行ファイルをビルドしない。
//! 書く前に、一覧の宣言を全部記述へ変えて目録を作る。記述に変換できない宣言や不変の識別子の重複がある場合は、ファイルを書かずにエラーで終了する。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B5。

#![forbid(unsafe_code)]

#[path = "目録のwrite_error.rs"]
mod 目録のwrite_error;
#[path = "目録の書き出し.rs"]
mod 目録の書き出し;

use std::process::ExitCode;

fn main() -> ExitCode {
    match 目録の書き出し::try_write目録のファイル(std::env::args_os().skip(1)) {
        Ok(書いたファイル) => {
            println!("目録を書き出した: {書いたファイル}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("目録を書き出せない: {理由}");
            ExitCode::FAILURE
        }
    }
}
