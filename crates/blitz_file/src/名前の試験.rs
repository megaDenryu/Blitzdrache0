//! ディレクトリ名・ファイル名・拡張子・ファイル名の雛形が、規則を破る名前を作れない理由で拒み、規則を守る名前を受けることを確かめる。
//!
//! 定数から作る口の破れはコンパイルの失敗であり試験で書けないため、同じ検査を通る実行時の口(`確かめて作る`・雛形の `鍵を入れる`)で確かめる。
#![allow(clippy::unwrap_used)]

use crate::{ディレクトリ名, ファイル名, ファイル名の雛形, 名前を作れない理由, 拡張子};

fn ディレクトリ名の理由(名前: &str) -> Option<名前を作れない理由> {
    ディレクトリ名::確かめて作る(名前.to_string()).err()
}

fn ファイル名の理由(名前: &str) -> Option<名前を作れない理由> {
    ファイル名::確かめて作る(名前.to_string()).err()
}

#[test]
fn ディレクトリ名は空と区切り文字と点の並びを拒む() {
    assert_eq!(ディレクトリ名の理由(""), Some(名前を作れない理由::空である));
    assert_eq!(ディレクトリ名の理由("a/b"), Some(名前を作れない理由::区切り文字を含む));
    assert_eq!(ディレクトリ名の理由("a\\b"), Some(名前を作れない理由::区切り文字を含む));
    assert_eq!(ディレクトリ名の理由("C:"), Some(名前を作れない理由::区切り文字を含む));
    assert_eq!(ディレクトリ名の理由("."), Some(名前を作れない理由::今の場所を指す));
    assert_eq!(ディレクトリ名の理由(".."), Some(名前を作れない理由::点が連なる));
    assert_eq!(ディレクトリ名の理由("a..b"), Some(名前を作れない理由::点が連なる));
}

#[test]
fn ディレクトリ名は日本語と点を1つ含む名前を受ける() {
    assert_eq!(ディレクトリ名の理由("編集データ"), None);
    assert_eq!(ディレクトリ名の理由("v1.2"), None);
}

#[test]
fn ファイル名は本体と拡張子の空を拒む() {
    assert_eq!(ファイル名の理由(".gitignore"), Some(名前を作れない理由::本体が空である));
    assert_eq!(ファイル名の理由("catalog."), Some(名前を作れない理由::拡張子が空である));
    assert_eq!(ファイル名の理由("a/b.txt"), Some(名前を作れない理由::区切り文字を含む));
    assert_eq!(ファイル名の理由("../b.txt"), Some(名前を作れない理由::区切り文字を含む));
}

#[test]
fn ファイル名は拡張子を持たない名前と拡張子を持つ名前を受ける() {
    assert_eq!(ファイル名の理由("LICENSE"), None);
    let カタログ = ファイル名::確かめて作る("catalog.blitzcatalog".to_string()).unwrap();
    assert!(カタログ.拡張子を持つか(拡張子::生成する("blitzcatalog")));
    assert!(!カタログ.拡張子を持つか(拡張子::生成する("blitzchunks")));
}

#[test]
fn 定数から作った名前は同じ文字列を表記する() {
    const カタログ: ファイル名 = ファイル名::生成する("catalog.blitzcatalog");
    const 台帳: ディレクトリ名 = ディレクトリ名::生成する("ledger");
    assert_eq!(カタログ.to_string(), "catalog.blitzcatalog");
    assert_eq!(台帳.to_string(), "ledger");
}

#[test]
fn 雛形は鍵を入れたファイル名を作り区切り文字を含む鍵を拒む() {
    const 生成物: ファイル名の雛形 = ファイル名の雛形::生成する("{}.blitzasset");
    assert_eq!(生成物.鍵を入れる(&"terrain").unwrap().to_string(), "terrain.blitzasset");
    assert_eq!(生成物.鍵を入れる(&"a/b").err(), Some(名前を作れない理由::区切り文字を含む));
    assert_eq!(生成物.鍵を入れる(&"..").err(), Some(名前を作れない理由::点が連なる));
    assert_eq!(生成物.to_string(), "{}.blitzasset");
}
