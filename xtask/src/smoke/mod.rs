//! DoD自動検証: assets/smoke/を一時コピーへ複製して実行時形式へ1度だけ焼き、シェーダーと焼いた実行時形式をステージごとに複製して、quad(ホットリロード+厳密判定)→bundle-roundtrip(描画束0個と載せ直し)→helmet→particles→dev-ui→shadow(輝度相対比較)→fox(アニメ差分)→fox-bundle-roundtrip(スキンを付けた束の往復)→cloth(布込み差分)→cloth-bundle-roundtrip(布を付けた束の往復)→cloth-then-skin-bundle-roundtrip(布を付けた束を外した直後にスキンを付けた束を足す)→fox-cape-bundle-roundtrip(スキンとマントを付けたキツネの束の往復)→post-resize(ポスト有効のままウィンドウ再構築)→scene-rect(シーンを提示画像の中の矩形へ描く)→ui-only-alternation(3Dの描画とUIだけの描画を交互に行う)の各ステージを順に実行する。
//! 参照: `_doc/開発スレッド/開発スレッド_2026-07-20_M0実装.md`「判断22」「判断29」「判断37」「判断45」「判断55」。

mod copy_setup;
mod launch_setting;
mod run_stage;
mod stage_catalog;
mod stages;
#[path = "ステージが読むシーン.rs"]
mod ステージが読むシーン;
#[path = "ステージの入力.rs"]
mod ステージの入力;
#[path = "描画束の往復のステージ.rs"]
mod 描画束の往復のステージ;

use std::process::ExitCode;

use crate::verify::{検証の出力の置き場名, 検証の出力ルート};

/// スモークが焼く実行時形式の原本の置き場。一時コピーしたソースから焼く先であり、既定の置き場を汚さない。ステージはここを直に読まない。
const スモークの実行時形式の置き場: 検証の出力の置き場名 = 検証の出力の置き場名::生成する("smoke_runtime_assets");

pub fn スモークを実行する() -> ExitCode {
    let アセットルート = match copy_setup::アセットを一時コピーする() {
        Ok(パス) => パス,
        Err(誤り) => {
            eprintln!("[xtask] アセットの一時コピーに失敗した: {誤り}");
            return ExitCode::FAILURE;
        }
    };
    let 実行時アセットルート = 検証の出力ルート::既定().名前が指す置き場(スモークの実行時形式の置き場);
    if !crate::compile_assets::既定を生成する() || !crate::compile_assets::実行時形式を生成する(&アセットルート, &実行時アセットルート, crate::asset_generator::世界名::板の世界) {
        return ExitCode::FAILURE;
    }

    if !stages::すべてのステージを実行する(&ステージの入力::ステージの入力の原本::生成する(実行時アセットルート)) {
        return ExitCode::FAILURE;
    }

    println!("[xtask] smoke成功: 検証層の検査・ピクセル判定・ホットリロードすべて成功で終了した");
    ExitCode::SUCCESS
}
