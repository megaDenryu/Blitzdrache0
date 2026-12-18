//! @purpose @see アセットID・世界の生成器のバージョンと、カタログが指す生成物のファイルの仕様の回帰テスト。
//!
//! 参照: `_doc/設計/エンジンのAPI/blitz_engineのAPI_世界.md`「2.5 ファイルの名前とカタログ」

#![allow(clippy::unwrap_used)]

use crate::テストの一時ファイルのパスの宣言::テストの一時ファイルのパス;
use crate::{try_カタログを実行時形式へ格納する, アセットID, ファイルに書くカタログ, 世界の生成器のバージョン, 実行時カタログのファイル};
use blitz_file::相対ファイルパス;

#[test]
fn アセットidは空の文字列を拒む() {
    assert!(アセットID::try_new("").is_err());
}

#[test]
fn アセットidは空でない名前から作れてその名前を返す() {
    match アセットID::try_new("quad") {
        Ok(id) => assert_eq!(id.文字列を返す(), "quad"),
        Err(エラー) => panic!("空でない名前からアセットIDを作れなかった: {エラー}"),
    }
}

#[test]
fn 世界の生成器のバージョンは0を拒む() {
    assert!(世界の生成器のバージョン::try_new(0).is_err());
}

#[test]
fn カタログの相対ファイルパスはカタログの入っているディレクトリへ繋がる() {
    let 相対 = 相対ファイルパス::try_from斜線で区切った表記("models/catalog_probe.blitzasset").unwrap();
    let id = アセットID::try_new("catalog_path_probe").unwrap();
    let mut 書くカタログ = ファイルに書くカタログ::empty();
    書くカタログ.登録する(id.clone(), 相対.clone());
    let バイト列 = try_カタログを実行時形式へ格納する(&書くカタログ).unwrap();
    let パス = テストの一時ファイルのパス::osの一時ディレクトリから組み立てる().テストの生成物("d4b_catalog_path");
    パス.try_一時ファイル経由で書き込む(&バイト列).unwrap();
    let 読んだ結果 = 実行時カタログのファイル::from宣言したファイル(&パス).try_読み込む();
    パス.try_消す().unwrap();
    let 読んだカタログ = 読んだ結果.unwrap();
    let 期待 = パス.親のディレクトリ().相対ファイルパスを繋ぐ(&相対);
    assert_eq!(読んだカタログ.項目を参照する(&id).unwrap().実行時パス(), &期待);
}
