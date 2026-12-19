//! @explain @contract @see 目録を書き出すライブラリ。ゲームのクレートが渡す目録に載せる型の一覧を目録にし、起動引数で指定したプロジェクトフォルダーの作業フォルダー(`.blitz/`)の中の目録のファイルへ書く。作業フォルダーが無ければ作る。
//!
//! エンジンの見本の実行ファイルも、外のゲームの実行ファイルも、自分の一覧を渡してこのライブラリの関数を呼ぶ。エンジンの見本の走らせ方は `cargo run -p blitz_game_catalog_export --features editor -- <プロジェクトフォルダー>` である(説明書 `_doc/設計/ネイティブ版エディターの使い方.md` の「2.18 ゲームオブジェクトのインスペクター」)。feature editor を付けないと、cargo はエンジンの見本の実行ファイルをビルドしない。
//! 書く前に、一覧の宣言を全部記述へ変えて目録を作る。記述に変換できない宣言や不変の識別子の重複がある場合は、ファイルを書かずにエラーで終了する。
//! 参照: `_doc/設計/人物のいる世界を歩くをゲームのリポジトリへ移す実装の設計.md` の「目録の書き出しのライブラリ」。

#![forbid(unsafe_code)]

#[path = "目録のwrite_error.rs"]
mod 目録のwrite_error;
#[path = "目録の書き出し.rs"]
mod 目録の書き出し;

use std::ffi::OsString;
use std::process::ExitCode;

use blitz_game_catalog::目録に載せる型List;

pub fn 起動の引数に従って目録を書き出して終了コードを返す(引数: impl IntoIterator<Item = OsString>, 目録に載せる型: 目録に載せる型List) -> ExitCode {
    match 目録の書き出し::try_write目録のファイル(引数, 目録に載せる型) {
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
