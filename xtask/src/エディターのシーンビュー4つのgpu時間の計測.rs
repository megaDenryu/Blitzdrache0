//! `editor-four-views-gpu-time` コマンド: ネイティブ版エディターをリリース版で、起動の引数 `--four-views-gpu-time` を渡して走らせ、見本「シーンビュー4つ」を 1920×1080 物理画素のメインのウインドウに出して、すべてのシーンビューの3Dを毎回描き直す1フレームのGPU時間をエディター自身に測らせて、その終了コードを返す入口。
//!
//! 性能の要求3(1フレームのGPU時間が16.7ミリ秒以内)を測る手段である。集計(場面ごとの中央値・95百分位・最大・GPUの名前)と判定はエディターが持ち、この入口は集計の写しも判定の閾値も持たず、終了コードだけを読む。
//! 常にリリース版で走らせ、引数を受け付けない。デバッグ版は Vulkan の検証層が有効になり遅いため、デバッグ版で測った時間は性能の要求の根拠にならないからである。
//! エディターは、垂直同期を待たずにすぐ出す提示の方式でレンダラーを作る。GPUがその方式に対応しなければ、垂直同期を待つ提示へ戻らずに失敗の終了コードで終わる。タイムスタンプに対応しないGPUでも、測れないことを報告して失敗で終わる。
//! GPUとウインドウを使うため、ほかのGPUの実行と重ねずに走らせる。内側の寸法 1920×1080 のウインドウを作れる画面(それより大きいモニタ)で走らせる。小さいモニタでは OS がウインドウを丸め、エディターが寸法の違いを理由に失敗で終わる。
//! 参照: `_doc/設計/レンダラーと表示の据え付けのAPI.md`「性能の要求」3、`_doc/設計/映し方と描き方の実装の設計.md`「5.1 性能の要求3の計測の手段」。

use std::process::{Command, ExitCode};

use crate::インストーラーの組み立て::エディターの実行ファイルのクレート;

/// エディターへ渡す、シーンビュー4つのGPU時間の計測を選ぶ引数。エディターの起動の指定(`crates/blitz_editor/src/起動の指定def.rs` の `シーンビュー4つのGPU時間の計測の語`)と同じ語である。
const シーンビュー4つのGPU時間の計測の引数: &str = "--four-views-gpu-time";

pub(crate) fn エディターのシーンビュー4つのgpu時間を計測する(引数一覧: &[String]) -> ExitCode {
    if let Some(知らない引数) = 引数一覧.first() {
        eprintln!("[xtask] editor-four-views-gpu-time失敗: このコマンドは引数を受け付けない(受け取った: {知らない引数})");
        return ExitCode::FAILURE;
    }
    let mut 命令 = Command::new("cargo");
    命令
        .current_dir(crate::リポジトリのパス::リポジトリのルート().外部の道具へ渡すパス())
        .args(["run", "--release", "--package"])
        .arg(エディターの実行ファイルのクレート::クレート名())
        .args(["--", シーンビュー4つのGPU時間の計測の引数]);
    println!("> {命令:?}");
    match 命令.status() {
        Ok(状態) if 状態.success() => {
            println!("[xtask] editor-four-views-gpu-time成功: エディターが合格と報告した(上限の判定と報告の行はエディターが持つ)");
            ExitCode::SUCCESS
        }
        Ok(状態) => {
            eprintln!("[xtask] editor-four-views-gpu-time失敗: 1フレームのGPU時間が上限を超えたか、測れなかったか、エディターが止まった({状態})");
            ExitCode::FAILURE
        }
        Err(誤り) => {
            eprintln!("[xtask] editor-four-views-gpu-time失敗: cargo を起こせなかった: {誤り}");
            ExitCode::FAILURE
        }
    }
}
