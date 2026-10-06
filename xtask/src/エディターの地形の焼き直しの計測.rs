//! `editor-terrain-rebake` コマンド: ネイティブ版エディターを起動の引数 `--terrain-rebake` で走らせ、どの描画の前にも地面1チャンクを焼き直してレンダラーの描画束を差し替える計測をエディター自身に行わせて、その終了コードを返す入口。
//!
//! 測るのは、焼く時間・差し替える時間・描画の間隔の中央値と最大と、差し替えを続けるあいだGPUの専用メモリの確保数と確保量が増え続けないかである(PR #216 のタスク1の一次計測)。
//! 集計と報告の行はエディターが出し、この入口は集計の写しを持たない。描く回数も渡さず、既定の回数はエディターの `焼き直しの計測の計画` の1か所が持つ。
//! 既定はリリース版で走らせる。所要時間を、インストールして使うエディターと同じ最適化で測るためである。`--debug` を付けるとデバッグ版で走らせ、検証層の指摘の件数が意味を持つ。
//! レンダラーはウィンドウを持たない生成の口を持たないため、この計測はウィンドウを1つ開く。GPUとウィンドウを使うため、ほかのGPUの実行と重ねずに走らせる。
//! 参照: `_doc/計測/地形の焼き直しの一次計測_2026-10-07.md`。

use std::path::Path;
use std::process::{Command, ExitCode};

use crate::インストーラーの組み立て::エディターの実行ファイルのクレート;

/// エディターへ渡す、地形の焼き直しの計測を選ぶ引数。エディターの起動の指定(`crates/blitz_editor/src/起動の指定の定義.rs` の `地形の焼き直しの計測の語`)と同じ語である。
const 地形の焼き直しの計測の引数: &str = "--terrain-rebake";
/// デバッグ版で走らせることを選ぶ、このコマンドの旗。
const デバッグ版の旗: &str = "--debug";

/// 構築の種類とは、エディターをリリース版で走らせるかデバッグ版で走らせるかの区別のことである。
enum 構築の種類 {
    リリース版,
    デバッグ版,
}

pub(crate) fn エディターの地形の焼き直しを計測する(引数一覧: &[String]) -> ExitCode {
    let 構築 = match 引数一覧 {
        [] => 構築の種類::リリース版,
        [旗] if 旗 == デバッグ版の旗 => 構築の種類::デバッグ版,
        _ => {
            eprintln!("[xtask] editor-terrain-rebake失敗: 受け付ける引数は {デバッグ版の旗} だけである(受け取った: {引数一覧:?})");
            return ExitCode::FAILURE;
        }
    };
    let クレート名 = エディターの実行ファイルのクレート::クレート名();
    let mut 命令 = Command::new("cargo");
    命令.current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("..")).arg("run");
    match 構築 {
        構築の種類::リリース版 => {
            命令.arg("--release");
        }
        構築の種類::デバッグ版 => {}
    }
    命令.args(["--package"]).arg(&クレート名).args(["--", 地形の焼き直しの計測の引数]);
    println!("> {命令:?}");
    match 命令.status() {
        Ok(状態) if 状態.success() => {
            println!("[xtask] editor-terrain-rebake成功: 計画の回数だけ焼き直して差し替え、GPUメモリが増え続けなかった");
            ExitCode::SUCCESS
        }
        Ok(状態) => {
            eprintln!("[xtask] editor-terrain-rebake失敗: 計測が不合格か、エディターが止まった({状態})");
            ExitCode::FAILURE
        }
        Err(誤り) => {
            eprintln!("[xtask] editor-terrain-rebake失敗: cargo を起こせなかった: {誤り}");
            ExitCode::FAILURE
        }
    }
}
