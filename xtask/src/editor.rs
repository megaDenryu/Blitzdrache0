//! @explain @purpose @external @see `editor` コマンド: 編集サーバー(`editor_server`)とeditor_webの開発サーバーを併せて起動する。
//! 一方が終了したらもう一方を道連れに止め、Ctrl+Cで割り込まれた場合も同じ後始末を通す。
//! 止め方は子孫まで含めた木ごとの終了であり、その理由と手段は`プロセス番号def.rs`が持つ。
//! この3つはどれも`xtask`自身の処理が走ることを前提にするため、強制終了には届かない。その下に
//! Windowsの仕事の束を敷き、`xtask`がどんな終わり方をしても子孫が残らないようにする
//! (参照: `親と道連れの強制終了.rs`)。
//! `--project <ルート>`を受け取った場合はそのまま`editor_server`へ引き渡す
//! (参照: `crates/editor_server/src/プロジェクトフォルダーdef.rs`)。検証用の使い捨てルートを渡すことで、
//! E2Eや検証が本物の`editor_data`を汚さずに済む。

use std::{process::Command, sync::Arc, time::Duration};

use blitz_file::絶対ディレクトリパス;

use self::{
    エディター画面フォルダーdef::エディター画面フォルダー, プロジェクトフォルダーdef::プロジェクトフォルダー, 停止台帳def::停止台帳, 子プロセスの木def::子プロセスの木, 親と道連れの強制終了::親と道連れに終わる子孫の束,
    開発サーバーのポート::開発サーバーの待ち受け口,
};

mod interrupt;
#[path = "editor/エディター画面フォルダーdef.rs"]
mod エディター画面フォルダーdef;
#[path = "editor/プロジェクトフォルダーdef.rs"]
pub(crate) mod プロジェクトフォルダーdef;
#[path = "editor/プロセス番号def.rs"]
mod プロセス番号def;
#[path = "editor/停止台帳def.rs"]
mod 停止台帳def;
#[path = "editor/子プロセスの木def.rs"]
mod 子プロセスの木def;
#[path = "editor/建物外形カタログ.rs"]
pub(crate) mod 建物外形カタログ;
#[path = "editor/親と道連れの強制終了.rs"]
mod 親と道連れの強制終了;
#[path = "editor/開発サーバーのポート.rs"]
mod 開発サーバーのポート;

pub fn try_エディターサーバーを起動する(追加引数: &[String]) -> Result<(), String> {
    let リポジトリ = crate::リポジトリのパス::リポジトリの中の木を組み立てる();
    let 画面フォルダー = エディター画面フォルダー::from宣言したパッケージ(リポジトリ.エディター画面のパッケージ().clone());
    let リポジトリルート = リポジトリ.このディレクトリ();
    let プロジェクトフォルダー = プロジェクトフォルダー::try_引数から解く(追加引数, リポジトリルート).map_err(|原因| 原因.to_string())?;

    let カタログ = 建物外形カタログ::try_write既定のファイル(リポジトリルート, &プロジェクトフォルダー)?;
    println!("建物外形カタログ: {カタログ}");
    if let Some(待ち受け口) = 開発サーバーの待ち受け口::vite設定から読み取る(&画面フォルダー) {
        待ち受け口.塞がっているなら残りの掃除を案内する();
    }

    let 台帳 = Arc::new(停止台帳::empty());
    interrupt::割り込みを捕らえて台帳の木を終わらせるようにする(Arc::clone(&台帳));
    let 道連れの束 = 親と道連れに終わる子孫の束::親が消えたら道連れにする設定で作る();

    let mut サーバー = try_編集サーバーを起動する(リポジトリルート, 追加引数)?;
    道連れの束.木を道連れに加える(&サーバー);
    台帳.木を登録する(サーバー.番号());
    let mut web開発サーバー = 画面フォルダー.開発サーバーの起動を試みる();
    if let Some(木) = web開発サーバー.as_ref() {
        道連れの束.木を道連れに加える(木);
        台帳.木を登録する(木.番号());
    }

    いずれかの終了を待つ(&mut サーバー, &mut web開発サーバー);
    後始末する(&mut サーバー, web開発サーバー);
    Ok(())
}

fn try_編集サーバーを起動する(リポジトリルート: &絶対ディレクトリパス, 追加引数: &[String]) -> Result<子プロセスの木, String> {
    Command::new("cargo")
        .args(["run", "-p", "editor_server"])
        .args(editor_serverへ渡す引数を組み立てる(追加引数))
        .current_dir(リポジトリルート.外部の道具へ渡すパス())
        .spawn()
        .map(子プロセスの木::from起動済みの子)
        .map_err(|原因| format!("編集サーバーの起動に失敗した: {原因}"))
}

/// @explain @purpose `cargo run`自身の引数と`editor_server`本体への引数を`--`で区切る。追加引数が無ければ
/// `--`ごと付けない(空の`--`が付いても実害は無いが、無駄な引数を渡さないほうが素直である)。
fn editor_serverへ渡す引数を組み立てる(追加引数: &[String]) -> Vec<String> {
    if 追加引数.is_empty() {
        return Vec::new();
    }
    let mut 結果 = vec!["--".to_string()];
    結果.extend(追加引数.iter().cloned());
    結果
}

fn いずれかの終了を待つ(サーバー: &mut 子プロセスの木, web開発サーバー: &mut Option<子プロセスの木>) {
    loop {
        if let Some(状態) = サーバー.終わっていれば終了状態を返す() {
            println!("編集サーバーが終了した（状態: {状態}）");
            return;
        }
        if let Some(木) = web開発サーバー.as_mut()
            && let Some(状態) = 木.終わっていれば終了状態を返す()
        {
            println!("editor_webの開発サーバーが終了した（状態: {状態}）");
            return;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

fn 後始末する(サーバー: &mut 子プロセスの木, web開発サーバー: Option<子プロセスの木>) {
    サーバー.木ごと終わらせて見送る();
    if let Some(mut 木) = web開発サーバー {
        木.木ごと終わらせて見送る();
    }
}
