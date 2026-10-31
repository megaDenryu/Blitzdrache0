#![allow(clippy::unwrap_used)]

use blitz_file::{ディレクトリ名, ファイル名, 相対ディレクトリパス, 絶対ディレクトリパス};

use super::super::ビルドの記録との一致の確認errordef::ビルドの記録との一致の確認Error;
use super::super::ビルドの記録のparseerrordef::ビルドの記録のparseError;
use super::super::ビルドの記録のファイルdef::ビルドの記録のファイル;
use super::super::ビルドの記録の組み立てerrordef::ビルドの記録の組み立てError;
use super::super::ファイルの記載def::ファイルの記載;
use super::super::内容の識別値def::内容の識別値;
use super::super::記録するファイルの役割def::記録するファイルの役割Kind as 役割;
use super::ビルドの記録;

fn 記載(役割: 役割, 名前: &str, 内容: &[u8]) -> ファイルの記載 {
    ファイルの記載::new(役割, ファイル名::try_new(名前.to_owned()).unwrap(), 内容の識別値::try_from読み手(内容).unwrap())
}

fn 四つの記載() -> Vec<ファイルの記載> {
    vec![
        記載(役割::エディターの実行ファイル, "blitz_editor.exe", b"editor"),
        記載(役割::エンジンの共有DLL, "blitz_engine_shared.dll", b"shared"),
        記載(役割::ゲームのDLL, "blitz_game_rules_dll.dll", b"game"),
        記載(役割::標準ライブラリのDLL, "std-0123.dll", b"std"),
    ]
}

#[test]
fn 組み立てと表記の往復() {
    let 記録 = ビルドの記録::try_from記載list(四つの記載()).unwrap();
    assert_eq!(ビルドの記録::try_parse表記(&記録.to_string()).unwrap(), 記録);
    let mut 三つの記載 = 四つの記載();
    三つの記載.pop();
    assert_eq!(ビルドの記録::try_from記載list(三つの記載), Err(ビルドの記録の組み立てError::役割が欠けた { 役割: 役割::標準ライブラリのDLL }));
    let mut 五つの記載 = 四つの記載();
    五つの記載.push(記載(役割::ゲームのDLL, "other.dll", b"x"));
    assert_eq!(ビルドの記録::try_from記載list(五つの記載), Err(ビルドの記録の組み立てError::役割が重なった { 役割: 役割::ゲームのDLL }));
}

#[test]
fn 版と形の誤りを断る() {
    let 表記 = ビルドの記録::try_from記載list(四つの記載()).unwrap().to_string();
    let 版違い = 表記.replacen("版1", "版2", 1);
    assert!(matches!(ビルドの記録::try_parse表記(&版違い), Err(ビルドの記録のparseError::版が違う { .. })));
    assert_eq!(ビルドの記録::try_parse表記(""), Err(ビルドの記録のparseError::版の行が無い));
    let 項目欠け = format!("{}\nゲームのDLL\tx.dll\n", 表記.lines().next().unwrap());
    assert!(matches!(ビルドの記録::try_parse表記(&項目欠け), Err(ビルドの記録のparseError::項目の数が違う { 行番号: 2, 項目の数: 2 })));
}

#[test]
fn 一致の確認は名前と内容の違いを見つける() {
    let 記録 = ビルドの記録::try_from記載list(四つの記載()).unwrap();
    assert_eq!(記録.check実際のファイルとの一致(&記載(役割::ゲームのDLL, "blitz_game_rules_dll.dll", b"game")), Ok(()));
    let 名前違い = 記録.check実際のファイルとの一致(&記載(役割::ゲームのDLL, "other.dll", b"game"));
    assert!(matches!(名前違い, Err(ビルドの記録との一致の確認Error::名前が違う { .. })));
    let 内容違い = 記録.check実際のファイルとの一致(&記載(役割::ゲームのDLL, "blitz_game_rules_dll.dll", b"changed"));
    assert!(matches!(内容違い, Err(ビルドの記録との一致の確認Error::内容が違う { .. })));
}

#[test]
fn 記録のファイルを書いて読める() {
    let 名前 = ディレクトリ名::try_new(format!("blitz_dev_build_record足場tests{}", std::process::id())).unwrap();
    let 置き場 = 絶対ディレクトリパス::try_osの一時ディレクトリ().unwrap().相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(名前));
    let ファイル = ビルドの記録のファイル::from置き場(&置き場);
    assert!(ファイル.try_readビルドの記録().is_err());
    let 記録 = ビルドの記録::try_from記載list(四つの記載()).unwrap();
    ファイル.try_writeビルドの記録(&記録).unwrap();
    assert_eq!(ファイル.try_readビルドの記録().unwrap(), 記録);
    置き場.try_中身ごと消す().unwrap();
}
