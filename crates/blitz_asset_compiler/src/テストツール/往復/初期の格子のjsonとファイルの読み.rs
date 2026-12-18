//! @explain @contract 道具が作る初期の格子の保存の形の回帰テスト。担当するのは、jsonへ書いて読み戻すと同じ値になることと、未対応の形式のバージョンをファイルの読みが拒むことである。

#![allow(clippy::unwrap_used)]

use crate::テストツール::建物の格子のソースtest準備::道具が作る初期の格子;
use crate::{建物の格子のソースエラー, 建物の格子ソース, 建物の格子置き場};

#[test]
fn 道具が作る初期の格子はjsonへ書いて読み戻しても同じ値になる() {
    let ソース = 道具が作る初期の格子("grid_initial");
    let 本文 = serde_json::to_string_pretty(&ソース).unwrap();
    let 読み戻し: 建物の格子ソース = serde_json::from_str(&本文).unwrap();
    assert_eq!(読み戻し, ソース);
}

#[test]
fn 形式版が未対応の格子はファイルの読みが拒む() {
    let mut ソース = 道具が作る初期の格子("grid_initial");
    ソース.形式版 = 99;
    let 本文 = serde_json::to_string(&ソース).unwrap();
    let ディレクトリ = 建物の格子置き場::fromプロジェクトフォルダー(&crate::テストツール::テストディレクトリtest準備::消さずに用意する("building_grid_initial"));
    let 格子のファイル = ディレクトリ.try_建物定義の格子ファイル(&ソース.建物定義ID).unwrap();
    let 一時ファイル = 格子のファイル.ファイル().clone();
    一時ファイル.try_親のディレクトリを作って一時ファイル経由で書き込む(本文.as_bytes()).unwrap();
    let 結果 = 格子のファイル.try_読んで解く();
    一時ファイル.try_消す().unwrap();
    assert!(matches!(結果, Err(建物の格子のソースエラー::形式のバージョンに対応していない { バージョン: 99, .. })));
}
