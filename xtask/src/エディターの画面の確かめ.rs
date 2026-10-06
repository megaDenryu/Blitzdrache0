//! `editor-smoke` コマンド: ネイティブ版エディターを起動の引数 `--screen-check <描く回数>` で走らせ、エディター自身に画面が出たことを判定させて、その終了コードを返す入口。
//!
//! エディターが判定するのは、シーンビューの矩形の中に3Dの絵があること・矩形の左のパネルの区域にUIがあること・検証層の指摘が0件であること・カメラを倒した後に自動露出が収束を待つ時間のうちに落ち着いたことである。
//! 判定と報告の行(自動露出の一次計測を含む)はエディターが出し、この入口は判定の写しを持たない。写しを持つと、判定を改めたときに2か所が食い違うためである。
//! デバッグ版を cargo に構築させて起こすのは、検証層がデバッグ版だけで有効になるためである。GPUとウィンドウを使うため、ほかのGPUの実行と重ねずに走らせる。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md` 段階Dの手順(9)の契約の6。

use std::path::Path;
use std::process::{Command, ExitCode};

use crate::インストーラーの組み立て::エディターの実行ファイルのクレート;

/// エディターへ渡す、画面の確かめを選ぶ引数。エディターの起動の指定と同じ語であることを、conform の正本と写しの定数の一致の検査が確かめる。
const 画面の確かめの引数: &str = "--screen-check";
/// 描く回数。起動から3分の1でカメラを倒し、その後に自動露出の収束を待つ時間(10秒)より長く描き続ける回数である。
const 描く回数: &str = "1200";

pub(crate) fn エディターの画面を確かめる() -> ExitCode {
    let クレート名 = エディターの実行ファイルのクレート::クレート名();
    println!("> cargo run --package {クレート名} -- {画面の確かめの引数} {描く回数}");
    let 終了状態 = Command::new("cargo")
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .args(["run", "--package"])
        .arg(&クレート名)
        .args(["--", 画面の確かめの引数, 描く回数])
        .status();
    match 終了状態 {
        Ok(状態) if 状態.success() => {
            println!("[xtask] editor-smoke成功: エディターの画面の確かめが合格した");
            ExitCode::SUCCESS
        }
        Ok(状態) => {
            eprintln!("[xtask] editor-smoke失敗: エディターの画面の確かめが不合格か、エディターが止まった({状態})");
            ExitCode::FAILURE
        }
        Err(誤り) => {
            eprintln!("[xtask] editor-smoke失敗: cargo を起こせなかった: {誤り}");
            ExitCode::FAILURE
        }
    }
}
