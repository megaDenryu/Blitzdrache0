//! @explain @see ファイルの開き方が、無いときだけ作る形・書き足す形・空にして書く形で、在るファイルの前の中身をそれぞれ別々に扱うことを確認する。
//! 参照: `_doc/設計/エンジンのAPI/blitz_fileのAPI.md`「5. 絶対パスの読み書きとファイルの開き方」

#![allow(clippy::unwrap_used)]

use std::io::Write;

use crate::{ディレクトリ名, ファイルの開き方, ファイル名, 相対ディレクトリパス, 絶対ディレクトリパス};

#[test]
fn ファイルの開き方は無いときだけ作る形と書き足す形と空にして書く形で既存の内容の扱いを分ける() {
    let 名前 = ディレクトリ名::try_new(format!("blitz_file_open_forms_{}", std::process::id())).unwrap();
    let ディレクトリ = 絶対ディレクトリパス::try_osの一時ディレクトリ().unwrap().相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(名前));
    ディレクトリ.try_中身ごと消す().unwrap();
    ディレクトリ.try_ディレクトリを作る().unwrap();
    let ログ = ディレクトリ.相対ファイルパスを繋ぐ(&相対ディレクトリパス::根().ファイル(ファイル名::new("log.txt")));
    ファイルの開き方::無いときだけ作る形.try_開く(&ログ).unwrap();
    let 二度目のエラー = ファイルの開き方::無いときだけ作る形.try_開く(&ログ).err().map(|エラー| エラー.kind());
    ファイルの開き方::書き足す形.try_開く(&ログ).unwrap().write_all(b"a").unwrap();
    ファイルの開き方::書き足す形.try_開く(&ログ).unwrap().write_all(b"b").unwrap();
    let 書き足した後 = ログ.try_readバイト列().unwrap();
    ファイルの開き方::空にして書く形.try_開く(&ログ).unwrap().write_all(b"c").unwrap();
    let 切り詰めた後 = ログ.try_readバイト列().unwrap();
    ディレクトリ.try_中身ごと消す().unwrap();
    let 表 = [
        ("無いときだけ作る形は在るファイルへ AlreadyExists を返す", 二度目のエラー == Some(std::io::ErrorKind::AlreadyExists)),
        ("書き足す形は前の中身に続ける", 書き足した後 == b"ab"),
        ("空にして書く形は前の中身を切り詰める", 切り詰めた後 == b"c"),
    ];
    let 失敗一覧: Vec<String> = 表.into_iter().filter(|(_, 成り立つ)| !*成り立つ).map(|(名前, _)| format!("見本「{名前}」が期待と違う")).collect();
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
