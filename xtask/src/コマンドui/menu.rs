//! @explain @purpose `cargo xtask menu`の入口。全コマンドを番号または矢印キーの対話、あるいは端末でない実行では
//! 番号入力だけの簡易一覧から選び、選ばれたコマンドをdispatchの対応表(`dispatch::割り当てる`)へ
//! そのまま渡して実行する。名前→実装の対応をここへ二重に持たないのはこのためである。

#[path = "menu/cursor.rs"]
mod cursor;
#[path = "menu/error.rs"]
mod error;
#[path = "menu/interactive.rs"]
mod interactive;
#[path = "menu/simple.rs"]
mod simple;
#[path = "menu/コマンド行def.rs"]
mod コマンド行def;
#[path = "menu/メニュー表示状態def.rs"]
mod メニュー表示状態def;
#[path = "menu/引数の行.rs"]
mod 引数の行;
#[path = "menu/引数フォームdef.rs"]
mod 引数フォームdef;
#[path = "menu/端末セッションdef.rs"]
mod 端末セッションdef;
#[path = "menu/選択の添字.rs"]
mod 選択の添字;

use std::io::IsTerminal;
use std::process::ExitCode;

use crate::dispatch;

use super::コマンドカタログ;
use super::コマンドカタログ::コマンド項目;
use コマンド行def::コマンド行;

pub(crate) fn 対話メニューを起動する() -> ExitCode {
    let 項目一覧 = コマンドカタログ::全件();
    let 選択位置 = if 対話端末か() {
        match interactive::try_項目一覧から1件を選ぶ(&項目一覧) {
            Ok(選択位置) => 選択位置,
            Err(破れ) => {
                eprintln!("[xtask] メニューの端末制御に失敗した: {破れ}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        simple::番号入力で1件を選ぶ(&項目一覧)
    };
    let Some(位置) = 選択位置 else {
        println!("[xtask] 何も選ばずに終了した");
        return ExitCode::SUCCESS;
    };
    let 項目 = &項目一覧[位置];
    let コマンド行 = コマンド行::fromコマンド名と引数の語(項目.ascii名(), 引数を尋ねる(項目));
    println!();
    println!("[xtask] 実行する: {}", コマンド行.to打ち直せる行());
    dispatch::割り当てる(コマンド行.語の並び())
}

/// @explain 引数の定義を持つコマンドだけ、定義を1件ずつ尋ねる。引数を1つも解釈しないコマンドは何も聞かずに実行する。
fn 引数を尋ねる(項目: &コマンド項目) -> Vec<String> {
    let 定義一覧 = 項目.引数定義一覧();
    if 定義一覧.is_empty() {
        return Vec::new();
    }
    println!();
    println!("使い方: cargo xtask {} {}", 項目.ascii名(), 項目.引数の構文().文字列());
    println!("引数を1件ずつ聞く。空Enterで省ける引数は省いたまま次へ進む。");
    引数フォームdef::引数フォーム::new(引数フォームdef::標準入力の読み手::new()).語一覧を尋ねる(定義一覧)
}

/// @explain 標準入力と標準出力の両方が端末につながっているときだけ矢印キーの対話モードへ入る。
/// パイプ実行では矢印キーの読み取りが成立しないため、番号入力だけの簡易モードへ落とす。
fn 対話端末か() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}
