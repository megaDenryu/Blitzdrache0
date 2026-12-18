//! @explain @see 建物の格子の台帳が、ディレクトリから読んだ格子のソースと解けた定義の両方を引ける仕様の回帰テスト。
//!
//! 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「建物の格子ソース」

#![allow(clippy::unwrap_used)]

use crate::テストツール::建物の格子のソースtest準備::{calc識別子, 道具が作る初期の格子};
use crate::{建物の格子のソースエラー, 建物の格子の台帳, 建物の格子置き場};

fn テストディレクトリを用意する(名前: &str) -> 建物の格子置き場 {
    let ルート = crate::テストツール::テストディレクトリtest準備::作り直す(&format!("building_grid_ledger_{名前}"));
    建物の格子置き場::fromプロジェクトフォルダー(&ルート)
}

fn 格子を1件置く(ディレクトリ: &建物の格子置き場, 文字列: &str) {
    ディレクトリ.try_建物定義の格子ファイル(&calc識別子(文字列)).unwrap().try_write建物の格子ソース(&道具が作る初期の格子(文字列)).unwrap();
}

#[test]
fn 格子ファイルを持たない建物のディレクトリは黙って読み飛ばさず型付きエラーで拒む() {
    let ディレクトリ = テストディレクトリを用意する("directory_without_grid_file");
    格子を1件置く(&ディレクトリ, "grid_house_a");
    std::fs::create_dir_all(ディレクトリ.このディレクトリ().外部の道具へ渡すパス().join("grid_house_typo")).unwrap();
    let 結果 = 建物の格子の台帳::try_ディレクトリから読む(&ディレクトリ);
    assert!(matches!(結果, Err(建物の格子のソースエラー::格子ファイルを持たない建物のディレクトリ { .. })));
}

#[test]
fn 台帳は解けた定義と格子のソースの両方を引ける() {
    let ディレクトリ = テストディレクトリを用意する("source_and_definition");
    格子を1件置く(&ディレクトリ, "grid_house_a");
    let 台帳 = 建物の格子の台帳::try_ディレクトリから読む(&ディレクトリ).unwrap();
    let 識別子 = calc識別子("grid_house_a");
    assert_eq!(台帳.識別子で引く(&識別子).unwrap().表示名(), "新しい建物");
    assert_eq!(台帳.格子ソースを識別子で引く(&識別子).unwrap().格子.升目一覧.len(), 1);
}
