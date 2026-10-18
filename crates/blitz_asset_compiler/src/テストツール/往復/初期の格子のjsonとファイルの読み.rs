//! 道具が作る初期の格子の保存の形の回帰テスト。担当するのは、jsonへ書いて読み戻すと同じ値になることと、未対応の形式版をファイルの読みが拒むことである。

#![allow(clippy::unwrap_used)]

use crate::テストツール::建物の格子のソースtest準備::道具が作る初期の格子;
use crate::{建物の格子のソースエラー, 建物の格子のファイル, 建物の格子ソース};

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
    let 一時ファイル = crate::テストツール::試験置き場test準備::直下のファイル(&crate::テストツール::試験置き場test準備::消さずに用意する("building_grid_initial"), "未対応版の格子.json");
    一時ファイル.try_一時ファイル経由で書き込む(本文.as_bytes()).unwrap();
    let 結果 = 建物の格子のファイル::new(一時ファイル.clone()).try_読んで解く();
    一時ファイル.try_消す().unwrap();
    assert!(matches!(結果, Err(建物の格子のソースエラー::形式版に対応していない { 版: 99, .. })));
}
