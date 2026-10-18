//! インストーラーへ入れる実行ファイルのリリースのビルドが、開発機のパスを実行ファイルへ残さないことの仕様。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断9」と `xtask/src/インストーラーの組み立て/置き換えるフォルダdef.rs` の置き換えの並び

use std::ffi::OsString;
use std::path::PathBuf;

use crate::インストーラーの組み立て::パスの置き換えdef::パスの置き換え;
use crate::インストーラーの組み立て::リポジトリルートdef::リポジトリルート;
use crate::インストーラーの組み立て::リリースのビルドの指定def::リリースのビルドの指定;
use crate::インストーラーの組み立て::置き換えるフォルダdef::置き換えるフォルダ;

/// 環境変数へ渡す値を組む区切りの文字。パスに含まれうる空白と衝突しない文字を選んである。
const 指定の区切り: char = '\u{1f}';

fn フォルダを並べる(利用者: Option<&str>, cargo: Option<&str>, リポジトリ: &str) -> 置き換えるフォルダ {
    let 環境変数の値 = |名前: &str| match 名前 {
        "USERPROFILE" => 利用者.map(OsString::from),
        "CARGO_HOME" => cargo.map(OsString::from),
        _ => None,
    };
    置き換えるフォルダ::from環境変数の値(環境変数の値, &リポジトリルート::from絶対パス(PathBuf::from(リポジトリ)))
}

/// 空白を含む利用者のフォルダとリポジトリを持つ開発機で、リリースのビルドが環境変数へ渡す値を区切りで割った指定の並び。
fn 空白を含むパスの開発機で指定を並べる() -> Vec<String> {
    let 環境変数の値 = |名前: &str| (名前 == "USERPROFILE").then(|| OsString::from(r"C:\Users\a b"));
    let ルート = リポジトリルート::from絶対パス(PathBuf::from(r"C:\devs\Blitz drache"));
    let 指定 = リリースのビルドの指定::new(置き換えるフォルダ::from環境変数の値(環境変数の値, &ルート));
    指定.環境変数へ渡す値().to_string_lossy().split(指定の区切り).map(str::to_string).collect()
}

struct 並びの見本 {
    見本の名前: &'static str,
    利用者のフォルダ: &'static str,
    cargoのフォルダ: Option<&'static str>,
    リポジトリのフォルダ: &'static str,
    期待の指定: Vec<&'static str>,
}

#[test]
fn インストーラーへ入れるリリースのビルドは実行時ライブラリを静的に取り込む() {
    let 指定の並び = 空白を含むパスの開発機で指定を並べる();
    assert_eq!(指定の並び[..2], ["-C", "target-feature=+crt-static"]);
}

#[test]
fn インストーラーへ入れるリリースのビルドは開発機のパスを置き換える指定を空白を含むパスも壊さない区切りで渡す() {
    let 指定の並び = 空白を含むパスの開発機で指定を並べる();
    assert_eq!(
        指定の並び[2..],
        [
            r"--remap-path-prefix=C:\Users\a b=~",
            r"--remap-path-prefix=C:\devs=..",
            r"--remap-path-prefix=C:\devs\Blitz drache=.",
        ]
    );
}

/// 環境変数の名前とフォルダの対応、フォルダと表記の対応を、rustc へ渡す指定の文字列で確かめる。USERPROFILE と CARGO_HOME を取り違えるか、Cargoのフォルダの表記を変えると落ちる。
#[test]
fn リポジトリの一つ上のフォルダが利用者のフォルダやcargoのフォルダを含むときは一つ上を置き換えず含む側を先に効かせ全部を利用者とcargoと一つ上とリポジトリの順に置き換える指定をrustcへ渡す() {
    let 見本一覧 = [
        並びの見本 {
            見本の名前: "一つ上が別の経路なら全部を置き換える",
            利用者のフォルダ: r"C:\Users\a",
            cargoのフォルダ: Some(r"C:\Users\a\.cargo"),
            リポジトリのフォルダ: r"C:\devs\Blitzdrache0",
            期待の指定: vec![
                r"--remap-path-prefix=C:\Users\a=~",
                r"--remap-path-prefix=C:\Users\a\.cargo=cargo",
                r"--remap-path-prefix=C:\devs=..",
                r"--remap-path-prefix=C:\devs\Blitzdrache0=.",
            ],
        },
        並びの見本 {
            見本の名前: "cargoのフォルダが利用者のフォルダの外にあり一つ上が別の経路でも全部を置き換える",
            利用者のフォルダ: r"C:\Users\a",
            cargoのフォルダ: Some(r"E:\cargo_home"),
            リポジトリのフォルダ: r"D:\work\Blitzdrache0",
            期待の指定: vec![
                r"--remap-path-prefix=C:\Users\a=~",
                r"--remap-path-prefix=E:\cargo_home=cargo",
                r"--remap-path-prefix=D:\work=..",
                r"--remap-path-prefix=D:\work\Blitzdrache0=.",
            ],
        },
        並びの見本 {
            見本の名前: "一つ上が利用者のフォルダを含むなら一つ上は置き換えない",
            利用者のフォルダ: r"C:\Users\a",
            cargoのフォルダ: None,
            リポジトリのフォルダ: r"C:\Blitzdrache0",
            期待の指定: vec![r"--remap-path-prefix=C:\Users\a=~", r"--remap-path-prefix=C:\Blitzdrache0=."],
        },
        並びの見本 {
            見本の名前: "一つ上が利用者のフォルダと同じなら一つ上は置き換えない",
            利用者のフォルダ: r"C:\Users\a",
            cargoのフォルダ: None,
            リポジトリのフォルダ: r"C:\Users\a\Blitzdrache0",
            期待の指定: vec![r"--remap-path-prefix=C:\Users\a=~", r"--remap-path-prefix=C:\Users\a\Blitzdrache0=."],
        },
        並びの見本 {
            見本の名前: "一つ上がcargoのフォルダを含むなら一つ上は置き換えない",
            利用者のフォルダ: r"C:\Users\a",
            cargoのフォルダ: Some(r"D:\cargo"),
            リポジトリのフォルダ: r"D:\Blitzdrache0",
            期待の指定: vec![r"--remap-path-prefix=C:\Users\a=~", r"--remap-path-prefix=D:\cargo=cargo", r"--remap-path-prefix=D:\Blitzdrache0=."],
        },
    ];
    for 見本 in 見本一覧 {
        let フォルダ = フォルダを並べる(Some(見本.利用者のフォルダ), 見本.cargoのフォルダ, 見本.リポジトリのフォルダ);
        let 指定: Vec<String> = フォルダ.置き換えの並び().iter().map(パスの置き換え::rustcへ渡す指定).collect();
        assert_eq!(指定, 見本.期待の指定, "{}", 見本.見本の名前);
    }
}
