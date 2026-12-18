//! @explain @purpose 設計オントロジーの規約検査の仕様のテストが共有する準備。ソースの原文を組み、conform の本番の工程(`原文一覧を検査する`)へ通して、報告に載った違反と警告を取り出す。
//! 本番の説明関数の並びを写さずに本番の入口へ通すのは、並びから説明関数を外した改悪を見逃さないためである。

use std::path::{Path, PathBuf};

use crate::conform::工程の時間の計測::工程の所要時間の集計;
use crate::conform::設計オントロジーの規約検査::走査の入口::原文一覧を検査する;

pub(super) fn ソース(名前: &str, 内容: &str) -> (PathBuf, String) {
    (Path::new(名前).to_path_buf(), 内容.to_string())
}

pub(super) fn 違反の説明一覧(ソース一覧: Vec<(PathBuf, String)>) -> Vec<String> {
    原文一覧を検査する(ソース一覧, &工程の所要時間の集計::new()).違反一覧().iter().map(|違反| 違反.説明.clone()).collect()
}

pub(super) fn 警告の在り処一覧(ソース一覧: Vec<(PathBuf, String)>) -> Vec<(PathBuf, usize)> {
    原文一覧を検査する(ソース一覧, &工程の所要時間の集計::new()).警告一覧().iter().map(|警告| (警告.パス.clone(), 警告.行番号)).collect()
}

pub(super) fn 警告の説明一覧(ソース一覧: Vec<(PathBuf, String)>) -> Vec<String> {
    原文一覧を検査する(ソース一覧, &工程の所要時間の集計::new()).警告一覧().iter().map(|警告| 警告.説明.clone()).collect()
}

pub(super) fn 違反の説明が期待どおりであることを確かめる(見本の名前: &str, ソース一覧: Vec<(&str, String)>, 期待する説明: &[&[&str]]) {
    let 説明一覧 = 違反の説明一覧(ソース一覧.into_iter().map(|(パス, 内容)| ソース(パス, &内容)).collect());
    assert_eq!(説明一覧.len(), 期待する説明.len(), "{見本の名前}: {説明一覧:?}");
    for (説明, 期待) in 説明一覧.iter().zip(期待する説明) {
        for 一部 in *期待 {
            assert!(説明.contains(一部), "{見本の名前}: `{一部}` が {説明一覧:?} に無い");
        }
    }
}

pub(super) const コマンド2つの定義: &str = "#[derive(Clone)]\npub enum 水平移動の操作 {\n    止まる,\n}\nimpl M不変Data for 水平移動の操作 {}\nimpl MStateMachineCommandInput for 水平移動の操作 {}\nimpl MCommand for 水平移動の操作 {}\n#[derive(Clone)]\npub enum ジャンプの操作 {\n    ジャンプする,\n}\nimpl M不変Data for ジャンプの操作 {}\nimpl MStateMachineCommandInput for ジャンプの操作 {}\nimpl MCommand for ジャンプの操作 {}\n";

pub(super) fn 組を足した内容(組の定義: &str) -> String {
    format!("{コマンド2つの定義}{組の定義}impl M不変Data for 胴体の命令 {{}}\nimpl MStateMachineCommandInput for 胴体の命令 {{}}\nimpl MCommandTuple for 胴体の命令 {{}}\n")
}
