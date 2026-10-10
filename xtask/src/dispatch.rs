//! コマンド名から実装への割り当て。担当するのは分類ごとの割り当てを順に試す進行だけであり、
//! モジュール構成は`main`が、説明文は`command_ui::usage`が持つ。分類ごとの割り当ての実体は
//! command_catalogと同じ9区分(core・asset・benchmark・measurement・play・render_check・
//! material_check・sky_environment・editor)の各ファイルが所有しており、この`mod.rs`はどの分類が引き受けるかを
//! 順に試すだけの進行を持つ。

#[path = "dispatch/asset.rs"]
mod asset;
#[path = "dispatch/benchmark.rs"]
mod benchmark;
#[path = "dispatch/core.rs"]
mod core;
#[path = "dispatch/editor.rs"]
mod editor;
#[path = "dispatch/measurement.rs"]
mod measurement;
#[path = "dispatch/play.rs"]
mod play;
#[path = "dispatch/描画の確認.rs"]
mod 描画の確認;
#[path = "dispatch/材質の確認.rs"]
mod 材質の確認;
#[path = "dispatch/空と環境.rs"]
mod 空と環境;

use std::process::ExitCode;

use crate::コマンドui::usage;

pub(crate) fn コマンド行の引数を割り当てる() -> ExitCode {
    割り当てる(&std::env::args().skip(1).collect::<Vec<String>>())
}

/// メニュー(`command_ui::menu`)からも呼ぶための内部向けの入口。名前→実装の対応をここへ二重に
/// 持たず、メニュー側はコマンド名と引数を組み立ててこの関数へ渡すだけにする。
pub(crate) fn 割り当てる(引数一覧: &[String]) -> ExitCode {
    let Some(名前) = 引数一覧.first().map(String::as_str) else {
        usage::使い方を表示する();
        return ExitCode::FAILURE;
    };
    let 残り引数 = &引数一覧[1..];
    core::中核コマンドを割り当てる(名前, 残り引数)
        .or_else(|| asset::アセットコマンドを割り当てる(名前, 残り引数))
        .or_else(|| benchmark::性能計測コマンドを割り当てる(名前, 残り引数))
        .or_else(|| measurement::律速切り分け計測コマンドを割り当てる(名前, 残り引数))
        .or_else(|| play::ゲーム実行コマンドを割り当てる(名前, 残り引数))
        .or_else(|| 描画の確認::描画検収コマンドを割り当てる(名前, 残り引数))
        .or_else(|| 材質の確認::材質検収コマンドを割り当てる(名前))
        .or_else(|| 空と環境::空環境コマンドを割り当てる(名前, 残り引数))
        .or_else(|| editor::エディターコマンドを割り当てる(名前, 残り引数))
        .unwrap_or_else(|| {
            usage::使い方を表示する();
            ExitCode::FAILURE
        })
}
