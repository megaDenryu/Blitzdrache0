//! ファイルの開き方が、在るファイルを空で作り直さず、書き足す形で開いたファイルの前の中身を切り詰めず、空にして書く形で開いたファイルの前の中身を切り詰めることを確かめる。
#![allow(clippy::unwrap_used)]

use std::io::Write;

use crate::{ディレクトリ名, ファイルの開き方, ファイル名, 相対ディレクトリパス, 絶対ディレクトリパス};

#[test]
fn 在るファイルは空で作り直さず書き足す形で開くと前の中身に続ける() {
    let 名前 = ディレクトリ名::try_new(format!("blitz_file_open_{}", std::process::id())).unwrap();
    let 置き場 = 絶対ディレクトリパス::try_osの一時ディレクトリ().unwrap().相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(名前));
    置き場.try_中身ごと消す().unwrap();
    置き場.try_ディレクトリを作る().unwrap();
    let ログ = 置き場.相対ファイルパスを繋ぐ(&相対ディレクトリパス::根().ファイル(ファイル名::new("log.txt")));
    ファイルの開き方::無いときだけ作る形.try_開く(&ログ).unwrap();
    assert_eq!(ファイルの開き方::無いときだけ作る形.try_開く(&ログ).unwrap_err().kind(), std::io::ErrorKind::AlreadyExists);
    ファイルの開き方::書き足す形.try_開く(&ログ).unwrap().write_all(b"a").unwrap();
    ファイルの開き方::書き足す形.try_開く(&ログ).unwrap().write_all(b"b").unwrap();
    assert_eq!(ログ.try_読む().unwrap(), b"ab");
    ファイルの開き方::空にして書く形.try_開く(&ログ).unwrap().write_all(b"c").unwrap();
    assert_eq!(ログ.try_読む().unwrap(), b"c", "空にして書く形で開くと前の中身を切り詰める");
    置き場.try_中身ごと消す().unwrap();
}
