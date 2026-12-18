//! @explain コード健康診断・規約系コマンドの割り当て。command_catalogの`core`分類と同じ範囲(コード健康診断・規約検査・Graphiteの生成物の照合・ブラウザ側の型の書き出し・設計の命題の検証・
//! 型計測・起動スモーク確認・描画の出力の照合・ビルドの中間データの掃除・対話メニュー・ドキュメントだけの規約検査・足場テストの検査・ブラウザ側の取り揃えの13件)を担当する。

use std::process::ExitCode;

use crate::コマンドui::menu;
use crate::{conform, graphiteの生成物の照合, smoke, verify, ブラウザ側の取り揃え, 型の分量, 契約の書き出し, 描画の出力の照合, 設計の検証};

pub(super) fn 中核コマンドを割り当てる(名前: &str, 引数一覧: &[String]) -> Option<ExitCode> {
    match 名前 {
        "verify" => Some(verify::コード健康診断を実行する(引数一覧)),
        "conform" => Some(conform::規約を検査する(引数一覧)),
        "scaffold-check" => Some(conform::足場テストの残りを検査する()),
        "conform-docs" => Some(conform::ドキュメントの規約を検査する()),
        "graphite-check" => Some(graphiteの生成物の照合::生成物を宣言から生成し直した結果と照合する()),
        "browser-contract-export" => Some(契約の書き出し::ブラウザ側の型を書き出す()),
        "browser-supply" => Some(ブラウザ側の取り揃え::ブラウザ側を取り揃える()),
        "design-verify" => Some(設計の検証::check設計の命題()),
        "type-metrics" => Some(型の分量::型ごとの分量を計測する()),
        "smoke" => Some(smoke::スモークを実行する(引数一覧)),
        "render-digest" => Some(描画の出力の照合::描画の出力の基準の表を書き出すか照合する(引数一覧)),
        "clean-build-cache" => Some(verify::ビルドの中間データを掃除する(引数一覧)),
        "menu" => Some(menu::対話メニューを起動する()),
        _ => None,
    }
}
