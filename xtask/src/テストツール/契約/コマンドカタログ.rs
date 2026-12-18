//! @contract @see コマンドカタログ(cargo xtask の一覧)の正本と dispatch の対応表が、同じコマンド名の集合を持つことの契約。
//! 参照: `.claude/規約/ツールとドキュメントの配置.md` の「ツールとドキュメントの配置」。ツールの唯一の入口は cargo xtask であり、引数なしで全コマンド一覧を表示する

use std::collections::BTreeSet;

use crate::コマンドui::コマンドカタログ::全件;

/// @explain @coupled dispatchの各分類ファイルが持つ`"名前" => Some(...)`という形の match式から、
/// コマンド名の集合を取り出す。分類ファイルの数だけ読む対象を持つのは、dispatchが
/// command_catalogと同じ8分類へ実装を分けているためである。
fn dispatchのコマンド名一覧() -> BTreeSet<&'static str> {
    let ソース一覧: [&str; 9] = [
        include_str!("../../dispatch/core.rs"),
        include_str!("../../dispatch/asset.rs"),
        include_str!("../../dispatch/benchmark.rs"),
        include_str!("../../dispatch/measurement.rs"),
        include_str!("../../dispatch/play.rs"),
        include_str!("../../dispatch/描画の確認.rs"),
        include_str!("../../dispatch/材質の確認.rs"),
        include_str!("../../dispatch/空と環境.rs"),
        include_str!("../../dispatch/editor.rs"),
    ];
    let mut 結果 = BTreeSet::new();
    for ソース in ソース一覧 {
        結果.extend(match式のコマンド名を取り出す(ソース));
    }
    結果
}

fn match式のコマンド名を取り出す(ソース: &'static str) -> BTreeSet<&'static str> {
    let 目印 = "\" => Some(";
    let mut 結果 = BTreeSet::new();
    let mut 残り = ソース;
    while let Some(位置) = 残り.find(目印) {
        let 手前 = &残り[..位置];
        if let Some(開始引用符) = 手前.rfind('"') {
            結果.insert(&手前[開始引用符 + 1..]);
        }
        残り = &残り[位置 + 目印.len()..];
    }
    結果
}

#[test]
fn コマンドカタログの正本が持つコマンド名の集合とdispatchが処理するコマンド名の集合が一致する() {
    let 正本名一覧: BTreeSet<&str> = 全件().iter().map(|項目| 項目.ascii名()).collect();
    assert_eq!(正本名一覧, dispatchのコマンド名一覧(), "command_catalogとdispatchのコマンド名が食い違っている");
}
