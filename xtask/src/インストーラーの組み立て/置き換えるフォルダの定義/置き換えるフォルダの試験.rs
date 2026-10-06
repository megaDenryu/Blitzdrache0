//! 置き換えの並び(一つ上のフォルダを置き換えない判定と順序)と、環境変数から読むフォルダと表記の対応を固定する試験。

use std::ffi::OsString;
use std::path::PathBuf;

use super::置き換えるフォルダ;
use crate::インストーラーの組み立て::パスの置き換えの定義::{パスの置き換え, 置き換え後の表記};
use crate::インストーラーの組み立て::リポジトリルートの定義::リポジトリルート;

fn フォルダを並べる(利用者: Option<&str>, cargo: Option<&str>, リポジトリ: &str) -> 置き換えるフォルダ {
    let 環境変数の値 = |名前: &str| match 名前 {
        "USERPROFILE" => 利用者.map(OsString::from),
        "CARGO_HOME" => cargo.map(OsString::from),
        _ => None,
    };
    置き換えるフォルダ::環境変数の値から作る(環境変数の値, &リポジトリルート::試験のために絶対パスから作る(PathBuf::from(リポジトリ)))
}

fn 表記の並び(フォルダ: 置き換えるフォルダ) -> Vec<置き換え後の表記> {
    フォルダ.置き換えの並び().iter().map(パスの置き換え::置き換え後).collect()
}

#[test]
fn 一つ上が私的なフォルダと別の経路なら広い順に全部を置き換える() {
    let 並び = 表記の並び(フォルダを並べる(Some(r"C:\Users\a"), Some(r"C:\Users\a\.cargo"), r"C:\devs\Blitzdrache0"));
    let 期待 = [
        置き換え後の表記::利用者のフォルダ,
        置き換え後の表記::Cargoのフォルダ,
        置き換え後の表記::リポジトリの一つ上のフォルダ,
        置き換え後の表記::リポジトリルート,
    ];
    assert_eq!(並び, 期待);
}

#[test]
fn 一つ上が利用者のフォルダを含むなら置き換えない() {
    let 上位 = 表記の並び(フォルダを並べる(Some(r"C:\Users\a"), None, r"C:\Blitzdrache0"));
    assert_eq!(上位, [置き換え後の表記::利用者のフォルダ, 置き換え後の表記::リポジトリルート]);
    let 同じ = 表記の並び(フォルダを並べる(Some(r"C:\Users\a"), None, r"C:\Users\a\Blitzdrache0"));
    assert_eq!(同じ, [置き換え後の表記::利用者のフォルダ, 置き換え後の表記::リポジトリルート]);
}

#[test]
fn 一つ上がcargoのフォルダを含むなら置き換えない() {
    let 並び = 表記の並び(フォルダを並べる(Some(r"C:\Users\a"), Some(r"D:\cargo"), r"D:\Blitzdrache0"));
    assert_eq!(並び, [置き換え後の表記::利用者のフォルダ, 置き換え後の表記::Cargoのフォルダ, 置き換え後の表記::リポジトリルート]);
}

/// 環境変数の名前とフォルダの対応、フォルダと表記の対応を、rustc へ渡す指定の文字列で確かめる。USERPROFILE と CARGO_HOME を取り違えるか、Cargoのフォルダの表記を変えると落ちる。
#[test]
fn 利用者のフォルダはチルダへcargoのフォルダはcargoへ置き換える() {
    let 指定: Vec<String> = フォルダを並べる(Some(r"C:\Users\a"), Some(r"E:\cargo_home"), r"D:\work\Blitzdrache0")
        .置き換えの並び()
        .iter()
        .map(パスの置き換え::rustcへ渡す指定)
        .collect();
    let 期待 = [
        r"--remap-path-prefix=C:\Users\a=~",
        r"--remap-path-prefix=E:\cargo_home=cargo",
        r"--remap-path-prefix=D:\work=..",
        r"--remap-path-prefix=D:\work\Blitzdrache0=.",
    ];
    assert_eq!(指定, 期待);
}
