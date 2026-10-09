//! エディター関連コマンドの割り当て。command_catalogの`editor`分類と同じ範囲
//! (エディターサーバーの起動・建物外形カタログの書き出し・建物1棟だけの焼き・型契約の書き出し・エディターのインストーラーの組み立て・エディターの画面の確かめ・エディターの地形の焼き直しの計測の7件)を担当する。

use std::process::ExitCode;

use crate::bake_building;
use crate::contract_export;
use crate::editor::{self, building_outline_catalog};
use crate::インストーラーの組み立て::インストーラーの組み立ての材料;
use crate::エディターの地形の焼き直しの計測;
use crate::エディターの画面の確かめ;

pub(super) fn エディターコマンドを割り当てる(名前: &str, 引数一覧: &[String]) -> Option<ExitCode> {
    match 名前 {
        "editor" => Some(実行結果を終了コードへ変換する(editor::エディターサーバーを起動する(引数一覧))),
        "building-outline-catalog" => Some(実行結果を終了コードへ変換する(building_outline_catalog::建物外形カタログを書き出す(引数一覧))),
        "bake-building" => Some(bake_building::建物1棟を焼いて起動する(引数一覧)),
        "contract-export" => Some(実行結果を終了コードへ変換する(contract_export::型契約を書き出す())),
        "installer" => Some(実行結果を終了コードへ変換する(
            インストーラーの組み立ての材料::check揃っていること().and_then(|材料| 材料.インストーラーを組み立てる()),
        )),
        "editor-smoke" => Some(エディターの画面の確かめ::エディターの画面を確かめる()),
        "editor-terrain-rebake" => Some(エディターの地形の焼き直しの計測::エディターの地形の焼き直しを計測する(引数一覧)),
        _ => None,
    }
}

fn 実行結果を終了コードへ変換する<誤りの型: std::fmt::Display>(結果: Result<(), 誤りの型>) -> ExitCode {
    match 結果 {
        Ok(()) => ExitCode::SUCCESS,
        Err(誤り) => {
            eprintln!("[xtask] {誤り}");
            ExitCode::FAILURE
        }
    }
}
