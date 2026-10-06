//! 置き換えの並び(一つ上のフォルダを置き換えない判定と順序)と、rustc へ渡す指定の値(+crt-static と 0x1f の区切り)を固定する試験。

use std::path::PathBuf;

use super::{リリースのビルドの指定, 置き換えるフォルダ};
use crate::インストーラーの組み立て::パスの置き換えの定義::{パスの置き換え, 置き換え後の表記};
use crate::インストーラーの組み立て::リポジトリルートの定義::リポジトリルート;

fn フォルダを並べる(利用者: Option<&str>, cargo: Option<&str>, リポジトリ: &str) -> 置き換えるフォルダ {
    let 置き換え = |フォルダ: Option<&str>, 置き換え後| フォルダ.map(|フォルダ| パスの置き換え::生成する(PathBuf::from(フォルダ), 置き換え後));
    置き換えるフォルダ {
        利用者のフォルダ: 置き換え(利用者, 置き換え後の表記::利用者のフォルダ),
        cargoのフォルダ: 置き換え(cargo, 置き換え後の表記::Cargoのフォルダ),
        リポジトリルート: リポジトリルート::試験のために絶対パスから作る(PathBuf::from(リポジトリ)),
    }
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

#[test]
fn 指定は静的な実行時ライブラリを先頭に持ち空白を含むパスを0x1fで区切って渡す() {
    let 指定 = リリースのビルドの指定::生成する(フォルダを並べる(Some(r"C:\Users\a b"), None, r"C:\devs\Blitz drache"));
    let 値 = 指定.環境変数へ渡す値().into_string().ok();
    let 期待 = [
        "-C",
        "target-feature=+crt-static",
        r"--remap-path-prefix=C:\Users\a b=~",
        r"--remap-path-prefix=C:\devs=..",
        r"--remap-path-prefix=C:\devs\Blitz drache=.",
    ];
    assert_eq!(値, Some(期待.join("\u{1f}")));
}
