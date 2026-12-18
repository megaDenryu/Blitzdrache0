//! @explain @see ルートの作り方が、相対パスの起動引数を作業ディレクトリを基準にした絶対パスへ直し、空のパスをルートにも絶対ファイルパスにもせず、実行環境から決まるルートを絶対パスで返し、利用者の設定ディレクトリを環境変数が決める場所へ置くことを確認する。
//! 参照: `_doc/設計/エンジンのAPI/blitz_fileのAPI.md`「4. ルートの作り方と絶対パス」

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use crate::{ルートの生成Error, 絶対ディレクトリパス, 絶対ファイルパス};

// @explain @contract OSの利用者の設定用ディレクトリが指すはずの場所を、環境変数だけから読む。環境変数は書き換えない。
#[cfg(windows)]
fn 設定の場所の見本() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(PathBuf::from)
}

#[cfg(not(windows))]
fn 設定の場所の見本() -> Option<PathBuf> {
    match std::env::var_os("XDG_CONFIG_HOME").filter(|値| !値.is_empty()) {
        Some(値) => Some(PathBuf::from(値)),
        None => std::env::var_os("HOME").map(|ホーム| PathBuf::from(ホーム).join(".config")),
    }
}

#[test]
fn 相対の起動引数は作業ディレクトリを基準にした絶対パスになる() {
    let ルート = 絶対ディレクトリパス::try_from起動引数("target/runtime_assets").unwrap();
    assert!(ルート.外部の道具へ渡すパス().is_absolute());
    assert!(ルート.外部の道具へ渡すパス().starts_with(std::env::current_dir().unwrap()));
}

#[test]
fn 空のパスはルートにも絶対ファイルパスにもならない() {
    let 表 = [
        ("起動引数の空のパスはルートにならない", 絶対ディレクトリパス::try_from起動引数("").err() == Some(ルートの生成Error::空である)),
        ("ダイアログの空のパスは絶対ファイルパスにならない", 絶対ファイルパス::try_fromダイアログで選ばれたもの("").err() == Some(ルートの生成Error::空である)),
    ];
    let 失敗一覧: Vec<String> = 表.into_iter().filter(|(_, 成り立つ)| !*成り立つ).map(|(名前, _)| format!("見本「{名前}」が期待と違う")).collect();
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}

#[test]
fn 実行環境から決まるルートは絶対パスになり利用者の設定のディレクトリは環境変数が決める場所になる() {
    assert!(絶対ディレクトリパス::try_fromダイアログで選ばれたもの("選んだ").unwrap().外部の道具へ渡すパス().is_absolute());
    assert!(絶対ディレクトリパス::try_osの一時ディレクトリ().unwrap().外部の道具へ渡すパス().is_absolute());
    assert!(絶対ディレクトリパス::try_osのフォントのディレクトリ().unwrap().外部の道具へ渡すパス().is_absolute());
    let 設定の場所 = 絶対ディレクトリパス::try_osの利用者の設定ディレクトリ().unwrap();
    assert!(設定の場所.外部の道具へ渡すパス().is_absolute());
    let 期待 = 設定の場所の見本().unwrap();
    assert_eq!(設定の場所.外部の道具へ渡すパス(), std::path::absolute(期待).unwrap());
}
