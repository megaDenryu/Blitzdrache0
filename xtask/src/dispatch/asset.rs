//! 資産生成・検査系コマンドの割り当て。command_catalogの`asset`分類と同じ範囲(glTF入力契約の
//! 検査・部品カタログ・検収描画・実行時アセット生成・検証用ソースアセット生成・生成物のソースアセットの取り揃え・焼いた実行時形式の照合の16件)を担当する。

use std::process::ExitCode;

use crate::{
    glbの確認, アセットのコンパイル, アセットの取得, アセットの監視, ゲームのマップの生成, ソースアセットの生成, 大気の参照の生成, 大規模世界のアセット, 焼いた実行時形式の照合, 部品の並びの描画, 部品の道具
};

pub(super) fn アセットコマンドを割り当てる(名前: &str, 引数一覧: &[String]) -> Option<ExitCode> {
    match 名前 {
        "check-glb" => Some(glbの確認::gltf入力契約を検査する(引数一覧)),
        "part-catalog" => Some(部品の道具::カタログを組み上げる(引数一覧)),
        "part-assembly" => Some(部品の道具::組み立てを突き合わせる(引数一覧)),
        "part-house-row-draw" => Some(部品の並びの描画::家の並びを検収する()),
        "part-frame-row-draw" => Some(部品の並びの描画::一間四方の骨格の並びを検収する()),
        "part-frame-chain-draw" => Some(部品の並びの描画::骨格を連ねた見本を撮影する()),
        "part-tree-row-draw" => Some(部品の並びの描画::木の並びを撮影する()),
        "compile-assets" => Some(アセットのコンパイル::実行時アセットを生成する(引数一覧)),
        "watch-assets" => Some(アセットの監視::アセットを監視して再生成する(引数一覧)),
        "gen-source-assets" => Some(ソースアセットの生成::検証用ソースアセットを生成する()),
        "supply-source-assets" => Some(ソースアセットの生成::生成物のソースアセットを揃える()),
        "gen-atmosphere-reference" => Some(大気の参照の生成::大気の期待値を生成する(引数一覧)),
        "gen-game-map" => Some(ゲームのマップの生成::クソゲー1本目の地図を生成する(引数一覧)),
        "large-world-assets" => Some(大規模世界のアセット::大規模世界アセットを生成する(引数一覧)),
        "bake-digest" => Some(焼いた実行時形式の照合::焼いた実行時形式を照合する(引数一覧)),
        "fetch-assets" => Some(アセットの取得::標準サンプルを取得する()),
        _ => None,
    }
}
