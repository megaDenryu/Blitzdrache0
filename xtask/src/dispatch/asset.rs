//! @explain 資産生成系コマンドの割り当て。command_catalogの`asset`分類と同じ範囲(実行時アセット生成・
//! 検証用ソースアセット生成・生成物のソースアセットの取り揃え・人物と会話のコマンドなどの14件)を担当する。

use std::process::ExitCode;

use crate::{
    アセットのコンパイル, アセットの取得, アセットの監視, ゲームのマップの生成, ゲームの会話のコマンド, ソースアセットの生成, プロジェクトのベイク, 人物と会話のコマンド, 大気の参照の生成, 建物と動物の見た目の書き出し
};

pub(super) fn アセットコマンドを割り当てる(名前: &str, 引数一覧: &[String]) -> Option<ExitCode> {
    match 名前 {
        "compile-assets" => Some(アセットのコンパイル::実行時アセットを生成する(引数一覧)),
        "bake-project" => Some(プロジェクトのベイク::プロジェクトをベイクする(引数一覧)),
        "building-prefabs" => Some(建物と動物の見た目の書き出し::建物と動物の見た目を書き出す(引数一覧)),
        "check-people" => Some(人物と会話のコマンド::人物と会話のコマンドを実行する("check-people", 引数一覧)),
        "judge-scenes" => Some(人物と会話のコマンド::人物と会話のコマンドを実行する("judge-scenes", 引数一覧)),
        "scene-table" => Some(人物と会話のコマンド::人物と会話のコマンドを実行する("scene-table", 引数一覧)),
        "list-dialogue" => Some(人物と会話のコマンド::人物と会話のコマンドを実行する("list-dialogue", 引数一覧)),
        "judge-scenes-in-game" => Some(ゲームの会話のコマンド::ゲームの会話のコマンドを実行する(引数一覧)),
        "watch-assets" => Some(アセットの監視::アセットを監視して再生成する(引数一覧)),
        "gen-source-assets" => Some(ソースアセットの生成::検証用ソースアセットを生成する()),
        "supply-source-assets" => Some(ソースアセットの生成::生成物のソースアセットを揃える()),
        "gen-atmosphere-reference" => Some(大気の参照の生成::大気の期待値を生成する(引数一覧)),
        "gen-game-map" => Some(ゲームのマップの生成::クソゲー1本目の地図を生成する(引数一覧)),
        "fetch-assets" => Some(アセットの取得::標準サンプルを取得する()),
        _ => None,
    }
}
