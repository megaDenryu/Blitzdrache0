//! インストーラーへ入れる実行ファイルのリリースのビルドが、開発機のパスを実行ファイルへ残さないことの仕様。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断9」と `xtask/src/インストーラーの組み立て/置き換えるフォルダdef.rs` の置き換えの並び

use std::ffi::OsString;
use std::path::PathBuf;

use crate::インストーラーの組み立て::パスの置き換えdef::{パスの置き換え, 置き換え後の表記};
use crate::インストーラーの組み立て::リポジトリルートdef::リポジトリルート;
use crate::インストーラーの組み立て::リリースのビルドの指定def::リリースのビルドの指定;
use crate::インストーラーの組み立て::置き換えるフォルダdef::置き換えるフォルダ;

fn フォルダを並べる(利用者: Option<&str>, cargo: Option<&str>, リポジトリ: &str) -> 置き換えるフォルダ {
    let 環境変数の値 = |名前: &str| match 名前 {
        "USERPROFILE" => 利用者.map(OsString::from),
        "CARGO_HOME" => cargo.map(OsString::from),
        _ => None,
    };
    置き換えるフォルダ::from環境変数の値(環境変数の値, &リポジトリルート::from絶対パス(PathBuf::from(リポジトリ)))
}

struct 並びの見本 {
    見本の名前: &'static str,
    cargoのフォルダ: Option<&'static str>,
    リポジトリのフォルダ: &'static str,
    期待の表記: Vec<置き換え後の表記>,
}

#[test]
fn インストーラーへ入れるリリースのビルドは実行時ライブラリを静的に取り込み開発機のパスを置き換える指定を空白を含むパスも壊さない区切りで渡す() {
    let 環境変数の値 = |名前: &str| (名前 == "USERPROFILE").then(|| OsString::from(r"C:\Users\a b"));
    let ルート = リポジトリルート::from絶対パス(PathBuf::from(r"C:\devs\Blitz drache"));
    let 指定 = リリースのビルドの指定::new(置き換えるフォルダ::from環境変数の値(環境変数の値, &ルート));
    let 期待 = [
        "-C",
        "target-feature=+crt-static",
        r"--remap-path-prefix=C:\Users\a b=~",
        r"--remap-path-prefix=C:\devs=..",
        r"--remap-path-prefix=C:\devs\Blitz drache=.",
    ];
    assert_eq!(指定.環境変数へ渡す値().into_string().ok(), Some(期待.join("\u{1f}")));
}

/// 環境変数の名前とフォルダの対応、フォルダと表記の対応を、rustc へ渡す指定の文字列で確かめる。USERPROFILE と CARGO_HOME を取り違えるか、Cargoのフォルダの表記を変えると落ちる。
#[test]
fn リポジトリの一つ上のフォルダが利用者のフォルダやcargoのフォルダを含むときは一つ上を置き換えず含む側を先に効かせ全部を利用者とcargoと一つ上とリポジトリの順に置き換える指定をrustcへ渡す() {
    let 見本一覧 = [
        並びの見本 {
            見本の名前: "一つ上が別の経路なら全部を置き換える",
            cargoのフォルダ: Some(r"C:\Users\a\.cargo"),
            リポジトリのフォルダ: r"C:\devs\Blitzdrache0",
            期待の表記: vec![
                置き換え後の表記::利用者のフォルダ,
                置き換え後の表記::Cargoのフォルダ,
                置き換え後の表記::リポジトリの一つ上のフォルダ,
                置き換え後の表記::リポジトリルート,
            ],
        },
        並びの見本 {
            見本の名前: "一つ上が利用者のフォルダを含むなら一つ上は置き換えない",
            cargoのフォルダ: None,
            リポジトリのフォルダ: r"C:\Blitzdrache0",
            期待の表記: vec![置き換え後の表記::利用者のフォルダ, 置き換え後の表記::リポジトリルート],
        },
        並びの見本 {
            見本の名前: "一つ上が利用者のフォルダと同じなら一つ上は置き換えない",
            cargoのフォルダ: None,
            リポジトリのフォルダ: r"C:\Users\a\Blitzdrache0",
            期待の表記: vec![置き換え後の表記::利用者のフォルダ, 置き換え後の表記::リポジトリルート],
        },
        並びの見本 {
            見本の名前: "一つ上がcargoのフォルダを含むなら一つ上は置き換えない",
            cargoのフォルダ: Some(r"D:\cargo"),
            リポジトリのフォルダ: r"D:\Blitzdrache0",
            期待の表記: vec![置き換え後の表記::利用者のフォルダ, 置き換え後の表記::Cargoのフォルダ, 置き換え後の表記::リポジトリルート],
        },
    ];
    for 見本 in 見本一覧 {
        let フォルダ = フォルダを並べる(Some(r"C:\Users\a"), 見本.cargoのフォルダ, 見本.リポジトリのフォルダ);
        let 並び: Vec<置き換え後の表記> = フォルダ.置き換えの並び().iter().map(パスの置き換え::置き換え後).collect();
        assert_eq!(並び, 見本.期待の表記, "{}", 見本.見本の名前);
    }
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
