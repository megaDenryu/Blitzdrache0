//! 検収の実行名の検証の回帰検査。呼ばれるのは`cargo test`だけである。
//!
//! 検証を置いた理由の裏返しを固定する。この文字列はWindowsのファイル名になるため、区切り・空白・
//! 禁止文字・予約された装置の名前のどれもが、起動までは成功して読み戻しで初めて破れる。
//!
//! 2つの構築の口が同じ判定であることも固定する。片方だけが緩いと、定数として書いた名前だけが
//! 検査をすり抜ける。原文の口はコンパイル時に落ちるため試験からは呼べないので、
//! 同じ判定関数を通っていることを`check実行名`の直呼びで見る。

#![allow(clippy::unwrap_used)]

use super::validation::{check実行名, 実行名の確認Error};
use super::検収の実行名;

#[test]
fn 英数字と下線とハイフンの文字列は通る() {
    assert_eq!(検収の実行名::try_new("flat").unwrap().to_string(), "flat");
    assert_eq!(検収の実行名::try_new("night_x4_1").unwrap().to_string(), "night_x4_1");
    assert!(検収の実行名::try_new("contrast-bc1").is_ok(), "ハイフンを含む1語が拒まれた");
    assert!(検収の実行名::try_new("Helmet2").is_ok(), "大文字と数字を含む1語が拒まれた");
}

#[test]
fn 空の文字列は拒まれる() {
    assert_eq!(check実行名(""), Some(実行名の確認Error::空である));
    assert!(検収の実行名::try_new("").is_err());
}

#[test]
fn 区切りを含む文字列は拒まれる() {
    for 文字列 in ["外/flat", "外\\flat", "C:flat"] {
        assert!(検収の実行名::try_new(文字列).is_err(), "{文字列}が通った");
    }
}

#[test]
fn 空白と制御文字を含む文字列は拒まれる() {
    for 文字列 in ["flat post", "flat\n", "flat\t", "flat\u{7}", "flat\u{0}", "flat\u{a0}", "flat\u{3000}"] {
        assert!(検収の実行名::try_new(文字列).is_err(), "{文字列:?}が通った");
    }
}

/// 点は拡張子の付け替えが読む区切りである。`a.b`は`a.raw`と`a.size`へ化け、別の実行の書き出しを上書きする。
#[test]
fn 点を含む文字列は拒まれる() {
    assert!(検収の実行名::try_new("flat.post").is_err(), "点を含む文字列が通った");
    assert!(検収の実行名::try_new("flat.").is_err(), "点で終わる文字列が通った");
}

#[test]
fn ファイル名に置けない記号を含む文字列は拒まれる() {
    for 文字列 in ["flat?", "flat*", "flat\"", "flat<", "flat>", "flat|"] {
        assert!(検収の実行名::try_new(文字列).is_err(), "{文字列}が通った");
    }
}

#[test]
fn 予約された装置の名前は大文字小文字を問わず拒まれる() {
    for 文字列 in ["CON", "con", "Nul", "aux", "COM1", "lpt9", "PRN"] {
        assert_eq!(check実行名(文字列), Some(実行名の確認Error::予約された装置の名前である), "{文字列}が予約された装置の名前として拒まれない");
        assert!(検収の実行名::try_new(文字列).is_err(), "{文字列}が通った");
    }
}

#[test]
fn 予約された装置の名前に似た文字列は通る() {
    for 文字列 in ["console", "con1", "com0", "com10", "nul_mask"] {
        assert!(検収の実行名::try_new(文字列).is_ok(), "{文字列}が誤って拒まれた");
    }
}

/// ASCII以外はすべて拒む。許可する文字を数え上げる形にしているため、数え落としが穴にならない。
#[test]
fn ascii以外の文字を含む文字列は拒まれる() {
    for 文字列 in ["対照の板", "flat対照", "ｆｌａｔ"] {
        assert!(検収の実行名::try_new(文字列).is_err(), "{文字列}が通った");
    }
}
