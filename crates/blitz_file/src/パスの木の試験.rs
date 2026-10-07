//! パスの木で宣言した構造体が、ルートの下の宣言どおりの絶対パスを返し、子のディレクトリと雛形と読み書きが働くことを確かめる。
#![allow(clippy::unwrap_used)]

use crate::{ディレクトリの中の項目, 名前を作れない理由, 絶対ディレクトリパス};

crate::パスの木! {
    /// 試験のための木。
    試験の木 {
        /// 目録。
        目録: ファイル = "catalog.blitzcatalog",
        /// 生成物。
        生成物(&'static str): ファイルの雛形 = "{}.blitzasset",
        /// 台帳のディレクトリ。
        台帳: ディレクトリ(台帳の木) = "ledger" {
            /// 公開完了印。
            公開完了印: ファイル = "published.marker",
        },
    }
}

// 試験ごとに別の置き場を、プロセスの番号を名前に入れてOSの一時ディレクトリの下へ作り直す。
fn 試験の置き場を作り直す(試験の名前: &str) -> 絶対ディレクトリパス {
    let 置き場 = std::env::temp_dir().join(format!("blitz_file_path_tree_{}_{試験の名前}", std::process::id()));
    if 置き場.exists() {
        std::fs::remove_dir_all(&置き場).unwrap();
    }
    std::fs::create_dir_all(&置き場).unwrap();
    絶対ディレクトリパス::起動引数から作る(置き場).unwrap()
}

#[test]
fn 宣言したファイルと子のディレクトリはルートの下の絶対パスになる() {
    let ルート = 試験の置き場を作り直す("絶対パス");
    let 木 = 試験の木::ルートから組み立てる(ルート.clone());
    let 根 = ルート.外部の道具へ渡すパス();
    assert_eq!(木.このディレクトリ(), &ルート);
    assert_eq!(木.目録().外部の道具へ渡すパス(), 根.join("catalog.blitzcatalog"));
    assert_eq!(木.台帳().このディレクトリ().外部の道具へ渡すパス(), 根.join("ledger"));
    assert_eq!(木.台帳().公開完了印().外部の道具へ渡すパス(), 根.join("ledger").join("published.marker"));
}

#[test]
fn 雛形は鍵を入れたファイルを返し区切り文字を含む鍵を拒む() {
    let ルート = 試験の置き場を作り直す("雛形");
    let 木 = 試験の木::ルートから組み立てる(ルート.clone());
    assert_eq!(木.生成物(&"terrain").unwrap().外部の道具へ渡すパス(), ルート.外部の道具へ渡すパス().join("terrain.blitzasset"));
    assert_eq!(木.生成物(&"../外").err(), Some(名前を作れない理由::区切り文字を含む));
}

#[test]
fn 宣言したファイルへ書いて読み戻し中身を並べられる() {
    let ルート = 試験の置き場を作り直す("読み書き");
    let 木 = 試験の木::ルートから組み立てる(ルート.clone());
    assert!(!木.台帳().公開完了印().在るか());
    木.台帳().公開完了印().親のディレクトリを作って一時ファイル経由で書き込む(b"first").unwrap();
    木.目録().一時ファイル経由で書き込む(b"catalog").unwrap();
    assert_eq!(木.台帳().公開完了印().読む().unwrap(), b"first");
    assert_eq!(木.目録().文字列として読む().unwrap(), "catalog");
    assert!(木.台帳().このディレクトリ().在るか());
    let 中身 = ルート.中身を並べる().unwrap();
    assert_eq!(中身, vec![ディレクトリの中の項目::ディレクトリ(木.台帳().このディレクトリ().clone()), ディレクトリの中の項目::ファイル(木.目録().clone())]);
}
