//! ディレクトリ名・ファイル名・拡張子・ファイル名の雛形が、規則を破る名前とファイルシステムが作れない名前を作れない理由で拒み、規則を守る名前を受けることを確かめる。
//!
//! 定数から作る口の破れはコンパイルの失敗でありテストで書けないため、同じ検査を通る実行時の口(`try_new`・雛形の `try_鍵を入れる`)で確かめる。
#![allow(clippy::unwrap_used)]

use crate::{ディレクトリ名, ファイル名, ファイル名の雛形, 名前の生成Error, 拡張子};

fn ディレクトリ名の理由(名前: &str) -> Option<名前の生成Error> {
    ディレクトリ名::try_new(名前.to_string()).err()
}

fn ファイル名の理由(名前: &str) -> Option<名前の生成Error> {
    ファイル名::try_new(名前.to_string()).err()
}

#[test]
fn ディレクトリ名は空と区切り文字と点の並びを拒む() {
    assert_eq!(ディレクトリ名の理由(""), Some(名前の生成Error::空である));
    assert_eq!(ディレクトリ名の理由("a/b"), Some(名前の生成Error::区切り文字を含む));
    assert_eq!(ディレクトリ名の理由("a\\b"), Some(名前の生成Error::区切り文字を含む));
    assert_eq!(ディレクトリ名の理由("C:"), Some(名前の生成Error::区切り文字を含む));
    assert_eq!(ディレクトリ名の理由("."), Some(名前の生成Error::今の場所を指す));
    assert_eq!(ディレクトリ名の理由(".."), Some(名前の生成Error::点が連なる));
    assert_eq!(ディレクトリ名の理由("a..b"), Some(名前の生成Error::点が連なる));
}

#[test]
fn ファイルシステムが作れない名前をディレクトリ名とファイル名の両方で拒む() {
    for 名前 in ["a<b", "a>b", "a\"b", "a|b", "a?b", "a*b"] {
        assert_eq!(ディレクトリ名の理由(名前), Some(名前の生成Error::使えない記号を含む), "{名前}");
        assert_eq!(ファイル名の理由(&format!("{名前}.txt")), Some(名前の生成Error::使えない記号を含む), "{名前}");
    }
    for 名前 in ["a\u{7}b", "a\tb", "a\u{7f}b", "a\u{85}b"] {
        assert_eq!(ディレクトリ名の理由(名前), Some(名前の生成Error::制御文字を含む), "{名前:?}");
        assert_eq!(ファイル名の理由(&format!("{名前}.txt")), Some(名前の生成Error::制御文字を含む), "{名前:?}");
    }
    assert_eq!(ディレクトリ名の理由("world."), Some(名前の生成Error::点か空白で終わる));
    assert_eq!(ディレクトリ名の理由("world "), Some(名前の生成Error::点か空白で終わる));
    assert_eq!(ファイル名の理由("world.txt "), Some(名前の生成Error::点か空白で終わる));
    for 名前 in ["CON", "con", "NUL", "com1", "LPT9", "Aux"] {
        assert_eq!(ディレクトリ名の理由(名前), Some(名前の生成Error::予約された装置の名前である), "{名前}");
        assert_eq!(ファイル名の理由(&format!("{名前}.txt")), Some(名前の生成Error::予約された装置の名前である), "{名前}");
    }
}

#[test]
fn 予約された装置の名前を含むだけの名前と日本語の名前は受ける() {
    for 名前 in ["CONSOLE", "nul_world", "com10", "LPT", "世界の名前", "編集データ"] {
        assert_eq!(ディレクトリ名の理由(名前), None, "{名前}");
    }
}

#[test]
fn ディレクトリ名は日本語と点を1つ含む名前を受ける() {
    assert_eq!(ディレクトリ名の理由("編集データ"), None);
    assert_eq!(ディレクトリ名の理由("v1.2"), None);
}

#[test]
fn ファイル名は本体と拡張子の空を拒む() {
    assert_eq!(ファイル名の理由(".gitignore"), Some(名前の生成Error::本体が空である));
    assert_eq!(ファイル名の理由("catalog."), Some(名前の生成Error::拡張子が空である));
    assert_eq!(ファイル名の理由("a/b.txt"), Some(名前の生成Error::区切り文字を含む));
    assert_eq!(ファイル名の理由("../b.txt"), Some(名前の生成Error::区切り文字を含む));
}

#[test]
fn ファイル名は拡張子を持たない名前と拡張子を持つ名前を受ける() {
    assert_eq!(ファイル名の理由("LICENSE"), None);
    let カタログ = ファイル名::try_new("catalog.blitzcatalog".to_string()).unwrap();
    assert!(カタログ.拡張子を持つか(拡張子::new("blitzcatalog")));
    assert!(!カタログ.拡張子を持つか(拡張子::new("blitzchunks")));
}

#[test]
fn 定数から作った名前は同じ文字列を表記する() {
    const カタログ: ファイル名 = ファイル名::new("catalog.blitzcatalog");
    const 台帳: ディレクトリ名 = ディレクトリ名::new("ledger");
    assert_eq!(カタログ.to_string(), "catalog.blitzcatalog");
    assert_eq!(台帳.to_string(), "ledger");
}

#[test]
fn 雛形は鍵を入れたファイル名を作り区切り文字を含む鍵を拒む() {
    const 生成物: ファイル名の雛形 = ファイル名の雛形::new("{}.blitzasset");
    assert_eq!(生成物.try_鍵を入れる(&"terrain").unwrap().to_string(), "terrain.blitzasset");
    assert_eq!(生成物.try_鍵を入れる(&"a/b").err(), Some(名前の生成Error::区切り文字を含む));
    assert_eq!(生成物.try_鍵を入れる(&"..").err(), Some(名前の生成Error::点が連なる));
    assert_eq!(生成物.to_string(), "{}.blitzasset");
}
