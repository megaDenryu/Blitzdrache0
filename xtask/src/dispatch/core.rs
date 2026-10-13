//! 検証・規約系コマンドの割り当て。command_catalogの`core`分類と同じ範囲(検証列・規約検査・Graphiteの生成物の照合・設計の命題の検証・
//! 型計測・起動スモーク確認・描画の出力の照合・ビルドの中間データの掃除・対話メニュー・裁定待ちの語の短い版の生成・文書だけの規約検査の11件)を担当する。

use std::process::ExitCode;

use crate::コマンドui::menu;
use crate::{conform, graphiteの生成物の照合, smoke, verify, 型の分量, 描画の出力の照合, 裁定待ちの語の短い版, 設計の検証};

pub(super) fn 中核コマンドを割り当てる(名前: &str, 引数一覧: &[String]) -> Option<ExitCode> {
    match 名前 {
        "verify" => Some(verify::検証列を実行する()),
        "conform" => Some(conform::規約を検査する()),
        "conform-docs" => Some(conform::文書の規約を検査する()),
        "graphite-check" => Some(graphiteの生成物の照合::生成物を宣言から生成し直した結果と照合する()),
        "design-verify" => Some(設計の検証::check設計の命題()),
        "type-metrics" => Some(型の分量::型ごとの分量を計測する()),
        "smoke" => Some(smoke::スモークを実行する(引数一覧)),
        "render-digest" => Some(描画の出力の照合::描画の出力の基準の表を書き出すか照合する(引数一覧)),
        "clean-build-cache" => Some(verify::ビルドの中間データを掃除する(引数一覧)),
        "menu" => Some(menu::対話メニューを起動する()),
        "gen-pending-short-definitions" => Some(裁定待ちの語の短い版::短い版を生成する()),
        _ => None,
    }
}
