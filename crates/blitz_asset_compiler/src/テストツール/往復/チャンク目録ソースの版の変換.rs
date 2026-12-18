//! @explain @contract チャンク目録ソースの版の変換の往復の回帰テスト。目録ファイルの先頭の宣言行が、版ごとに最新版のチャンク一辺へ変換され、不正な宣言行が型付きエラーで拒まれる。

#![allow(clippy::unwrap_used)]

use crate::error::チャンク目録のコンパイルError;
use crate::テストツール::テストディレクトリtest準備::{作り直す, 直下のファイル};
use crate::{try_チャンク目録ソースを読み込む, アセットのコンパイルError, チャンク目録ソース};

/// @explain @purpose 宣言行だけを書いた目録ファイルを一時ファイルへ置き、公開の読み込みで読む。テストごとに別の名前のディレクトリへ書くのは、並行実行のテストどうしが同じファイルを上書きし合わないためである。
fn 宣言行を読み込む(テストの名前: &str, 宣言行: &str) -> Result<チャンク目録ソース, アセットのコンパイルError> {
    let ディレクトリ = 作り直す(&format!("目録の版_{テストの名前}"));
    let ファイル = 直下のファイル(&ディレクトリ, "目録.txt");
    ファイル.try_一時ファイル経由で書き込む(宣言行.as_bytes()).unwrap();
    try_チャンク目録ソースを読み込む(&ファイル)
}

#[test]
fn 版一の二欄は百メートルへ変換する() {
    let Ok(目録) = 宣言行を読み込む("版1", "blitz_chunk_directory 1") else {
        panic!("版1を変換できなかった");
    };
    assert_eq!(目録.一辺().f32値(), 100.0);
}

#[test]
fn 版二の正常な一辺を読む() {
    let Ok(目録) = 宣言行を読み込む("版2", "blitz_chunk_directory 2 256") else {
        panic!("版2を変換できなかった");
    };
    assert_eq!(目録.一辺().f32値(), 256.0);
}

#[test]
fn 版二の一辺欄欠落を拒む() {
    assert!(matches!(
        宣言行を読み込む("版2欠落", "blitz_chunk_directory 2"),
        Err(アセットのコンパイルError::チャンク目録不正(チャンク目録のコンパイルError::形式宣言不正(_)))
    ));
}

#[test]
fn 版二の非数値を拒む() {
    assert!(matches!(
        宣言行を読み込む("版2非数値", "blitz_chunk_directory 2 abc"),
        Err(アセットのコンパイルError::チャンク目録不正(チャンク目録のコンパイルError::形式宣言不正(_)))
    ));
}

#[test]
fn 版二の負値を拒む() {
    assert!(matches!(
        宣言行を読み込む("版2負値", "blitz_chunk_directory 2 -1"),
        Err(アセットのコンパイルError::チャンク目録不正(チャンク目録のコンパイルError::チャンク一辺不正(_)))
    ));
}

#[test]
fn 版二の無限大を拒む() {
    assert!(matches!(
        宣言行を読み込む("版2無限大", "blitz_chunk_directory 2 inf"),
        Err(アセットのコンパイルError::チャンク目録不正(チャンク目録のコンパイルError::チャンク一辺不正(_)))
    ));
}

#[test]
fn 未対応の版三を拒む() {
    assert!(matches!(
        宣言行を読み込む("版3", "blitz_chunk_directory 3"),
        Err(アセットのコンパイルError::チャンク目録不正(チャンク目録のコンパイルError::未対応のバージョン(_)))
    ));
}

#[test]
fn 形式名違いを拒む() {
    assert!(matches!(
        宣言行を読み込む("形式名違い", "other 2 256"),
        Err(アセットのコンパイルError::チャンク目録不正(チャンク目録のコンパイルError::形式宣言不正(_)))
    ));
}

#[test]
fn 空行を拒む() {
    assert!(matches!(宣言行を読み込む("空行", ""), Err(アセットのコンパイルError::チャンク目録不正(チャンク目録のコンパイルError::形式宣言不正(_)))));
}
