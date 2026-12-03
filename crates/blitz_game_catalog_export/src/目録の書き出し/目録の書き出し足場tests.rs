#![allow(clippy::unwrap_used)]

use std::ffi::OsString;

use blitz_file::絶対ディレクトリパス;
use blitz_game_catalog::{目録, 目録に載せる型List, 目録に載せる型Listの変換Error, 目録の生成Error};
use blitz_game_rules::見本;

use super::try_引数のプロジェクトフォルダーへ目録を書き出す;

#[test]
fn 書き出した目録を読み戻すと一覧から作った目録と同じになる() {
    let 書き出し先 = 絶対ディレクトリパス::try_osの一時ディレクトリ()
        .unwrap()
        .相対ディレクトリパスを繋ぐ(&blitz_file::相対ディレクトリパス::根().ディレクトリ(blitz_file::ディレクトリ名::new("目録の書き出しの足場")));
    書き出し先.try_ディレクトリを作る().unwrap();
    let 書いたファイル = try_引数のプロジェクトフォルダーへ目録を書き出す([OsString::from(書き出し先.外部の道具へ渡すパス())]).unwrap();
    let 中身 = 書いたファイル.try_read文字列().unwrap();
    書き出し先.try_中身ごと消す().unwrap();
    println!("{書いたファイル}\n{中身}");
    let 読んだ目録 = 目録::try_parse目録のファイルの中身(&中身).unwrap();
    assert_eq!(読んだ目録, blitz_game_rules::目録に載せる型list().try_into目録().unwrap());
    assert_eq!(読んだ目録.ゲームの物の型の記述list().len(), 3);
    assert_eq!(読んだ目録.ゲームのコンポーネントの記述list().len(), 2);
}

#[test]
fn 引数がプロジェクトフォルダーの1つでなければ断る() {
    assert!(try_引数のプロジェクトフォルダーへ目録を書き出す(Vec::<OsString>::new()).is_err());
    assert!(try_引数のプロジェクトフォルダーへ目録を書き出す([OsString::from("a"), OsString::from("b")]).is_err());
}

#[test]
fn 同じ型を2回並べると識別子の重なりで断る() {
    let 結果 = 目録に載せる型List::default().with型::<見本::扉の動き>().with型::<見本::扉の動き>().try_into目録();
    assert!(matches!(結果, Err(目録に載せる型Listの変換Error::目録を作れない(目録の生成Error::ゲームのコンポーネントの識別子が重なる(_)))));
}

#[test]
fn 一覧に無いコンポーネントを型の欄が求めると断る() {
    let 結果 = 目録に載せる型List::default().with型::<見本::取っ手>().try_into目録();
    assert!(matches!(結果, Err(目録に載せる型Listの変換Error::目録を作れない(目録の生成Error::欄が目録に無いゲームのコンポーネントを求める { .. }))));
}
