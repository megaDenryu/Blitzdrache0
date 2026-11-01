//! 資産生成系コマンドの割り当て。command_catalogの`asset`分類と同じ範囲(家の並びの検収描画・実行時アセット生成・
//! 検証用ソースアセット生成・生成物のソースアセットの取り揃えなどの8件)を担当する。

use std::process::ExitCode;

use crate::{
    アセットのコンパイル, アセットの取得, アセットの監視, ゲームのマップの生成, ソースアセットの生成, 大気の参照の生成, 部品の並びの描画
};

pub(super) fn アセットコマンドを割り当てる(名前: &str, 引数一覧: &[String]) -> Option<ExitCode> {
    match 名前 {
        "part-house-row-draw" => Some(部品の並びの描画::家の並びを検収する()),
        "compile-assets" => Some(アセットのコンパイル::実行時アセットを生成する(引数一覧)),
        "watch-assets" => Some(アセットの監視::アセットを監視して再生成する(引数一覧)),
        "gen-source-assets" => Some(ソースアセットの生成::検証用ソースアセットを生成する()),
        "supply-source-assets" => Some(ソースアセットの生成::生成物のソースアセットを揃える()),
        "gen-atmosphere-reference" => Some(大気の参照の生成::大気の期待値を生成する(引数一覧)),
        "gen-game-map" => Some(ゲームのマップの生成::クソゲー1本目の地図を生成する(引数一覧)),
        "fetch-assets" => Some(アセットの取得::標準サンプルを取得する()),
        _ => None,
    }
}
