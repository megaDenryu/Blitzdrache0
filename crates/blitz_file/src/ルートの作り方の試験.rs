//! ルートの作り方が、相対パスの起動引数もOSのディレクトリも絶対パスへ直し、空のパスを拒むことを確かめる。
#![allow(clippy::unwrap_used)]

use crate::{ルートを作れない理由, 絶対ディレクトリパス};

#[test]
fn 相対パスの起動引数は作業ディレクトリを基準にした絶対パスになる() {
    let ルート = 絶対ディレクトリパス::起動引数から作る("target/runtime_assets").unwrap();
    assert!(ルート.外部の道具へ渡すパス().is_absolute());
    assert!(ルート.外部の道具へ渡すパス().starts_with(std::env::current_dir().unwrap()));
}

#[test]
fn ダイアログで選ばれたものとosのディレクトリは絶対パスになる() {
    assert!(絶対ディレクトリパス::ダイアログで選ばれたものから作る("選んだ").unwrap().外部の道具へ渡すパス().is_absolute());
    assert!(絶対ディレクトリパス::osの一時ディレクトリ().unwrap().外部の道具へ渡すパス().is_absolute());
    assert!(絶対ディレクトリパス::osのフォントのディレクトリ().unwrap().外部の道具へ渡すパス().is_absolute());
}

#[test]
fn 空のパスはルートにならない() {
    assert_eq!(絶対ディレクトリパス::起動引数から作る("").err(), Some(ルートを作れない理由::空である));
}
