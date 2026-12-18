//! @explain エディター関連コマンドの割り当て。command_catalogの`editor`分類と同じ範囲
//! (エディターサーバーの起動・建物外形カタログの書き出し・建物1棟だけのベイク・型契約の書き出し・エディターのインストーラーの組み立て・エディターの画面の自動テスト・エディターのシーンビュー4つのGPU時間の計測・エディターの画面なしの起動のWeb確認・Web の画面のビルドと開発用の実行ファイルの隣へのコピー・建物と動物の見た目の配布データを開発用の実行ファイルの隣へ組むこと・開発中のビルドを組んでフォルダーへ並べる試遊のビルド・UIのカタログの起動の12件)を担当する。

use std::process::ExitCode;

use crate::editor::{self, 建物外形カタログ};
use crate::webの画面のコピー;
use crate::インストーラーの組み立て::インストーラーの組み立ての材料;
use crate::エディターのweb確認;
use crate::エディターのシーンビュー4つのgpu時間の計測;
use crate::エディターの画面の自動テスト;
use crate::契約の書き出し;
use crate::建物を焼く;
use crate::見た目の配布データの組み立て;
use crate::試遊のビルド;

pub(super) fn エディターコマンドを割り当てる(名前: &str, 引数一覧: &[String]) -> Option<ExitCode> {
    match 名前 {
        "editor" => Some(to終了コード(editor::try_エディターサーバーを起動する(引数一覧))),
        "building-outline-catalog" => Some(to終了コード(建物外形カタログ::try_write建物外形カタログ(引数一覧))),
        "bake-building" => Some(建物を焼く::建物1棟を焼いて起動する(引数一覧)),
        "contract-export" => Some(to終了コード(契約の書き出し::try_write型契約())),
        "installer" => Some(to終了コード(インストーラーの組み立ての材料::check揃っていること().and_then(|材料| 材料.try_インストーラーを組み立てる()))),
        "editor-smoke" => Some(エディターの画面の自動テスト::checkエディターの画面()),
        "editor-four-views-gpu-time" => Some(エディターのシーンビュー4つのgpu時間の計測::エディターのシーンビュー4つのgpu時間を計測する(引数一覧)),
        "editor-web-check" => Some(エディターのweb確認::エディターのwebを確認する(引数一覧)),
        "editor-browser" => Some(webの画面のコピー::webの画面をビルドしてコピーする()),
        "editor-looks" => Some(見た目の配布データの組み立て::開発用の実行ファイルの隣へ配布データを組む()),
        "playtest-build" => Some(試遊のビルド::試遊のビルドを走らせる()),
        "ui-catalog" => Some(crate::uiのカタログの起動::uiのカタログを起動する(引数一覧)),
        _ => None,
    }
}

fn to終了コード<エラーの型: std::fmt::Display>(結果: Result<(), エラーの型>) -> ExitCode {
    match 結果 {
        Ok(()) => ExitCode::SUCCESS,
        Err(エラー) => {
            eprintln!("[xtask] {エラー}");
            ExitCode::FAILURE
        }
    }
}
