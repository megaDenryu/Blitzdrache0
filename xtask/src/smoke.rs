//! @explain @see DoD自動検証: assets/smoke/を一時コピーへ複製して実行時形式へ1度だけ焼き、シェーダーと焼いた実行時形式をステージごとに複製して、quad(ホットリロード+厳密判定)→bundle-roundtrip(描画束0個と載せ直し)→helmet→particles→dev-ui(本体の代わりに開発用の実行ファイルblitz_app_devを起こし、開発用の画面を起動の時点から出す)→shadow(輝度相対比較)→fox(アニメ差分)→fox-bundle-roundtrip(スキンを付けた束の往復)→cloth(布込み差分)→cloth-bundle-roundtrip(布を付けた束の往復)→cloth-then-skin-bundle-roundtrip(布を付けた束を外した直後にスキンを付けた束を足す)→fox-cape-bundle-roundtrip(スキンとマントを付けたキツネの束の往復)→post-resize(ポスト有効のままウインドウ再構築)→scene-rect(シーンを提示画像の中の矩形へ描く)→ui-only-alternation(blitz_app_devを起こし、3Dの描画とUIだけの描画を交互に行う)→two-windows(2つ目のOSのウインドウへも描き、その寸法を変えるあいだGPUの全作業の完了を待たない)→parallel-full-view(平行投影の完全な描き方の視点を描き、床と背景の色の位置を判定する)の各ステージを順に実行する。
//! 参照: `_doc/開発スレッド/開発スレッド_2026-07-20_M0実装.md`「判断22」「判断29」「判断37」「判断45」「判断55」。

#[path = "smoke/stages.rs"]
mod stages;
#[path = "smoke/コピーの準備.rs"]
mod コピーの準備;
#[path = "smoke/ステージが読むシーン.rs"]
mod ステージが読むシーン;
#[path = "smoke/ステージのカタログ.rs"]
mod ステージのカタログ;
#[path = "smoke/ステージの入力.rs"]
mod ステージの入力;
#[path = "smoke/ステージの実行.rs"]
mod ステージの実行;
#[path = "smoke/描画束の往復のステージ.rs"]
mod 描画束の往復のステージ;
#[path = "smoke/標準サンプルの確認.rs"]
mod 標準サンプルの確認;
#[path = "smoke/起動設定def.rs"]
mod 起動設定def;

use std::process::ExitCode;

use crate::verify::コード健康診断の出力ルート;

/// @contract @purpose スモークはステージを選ぶ引数を取らない。引数を黙って捨てると、利用者は指定した検証計画が走ったと誤って読むため、引数があれば何も走らせずに失敗で終える。
pub fn スモークを実行する(引数一覧: &[String]) -> ExitCode {
    if !引数一覧.is_empty() {
        eprintln!("[xtask] smokeは引数を取らない(受け取った引数: {})", 引数一覧.join(" "));
        return ExitCode::FAILURE;
    }
    let 未取得のシーン名 = 標準サンプルの確認::find取得していない標準サンプルのシーン名();
    if !未取得のシーン名.is_empty() {
        eprintln!("[xtask] smoke失敗: 標準サンプルを取得していない({})。cargo xtask fetch-assets を走らせて取得してからやり直す", 未取得のシーン名.join("・"));
        return ExitCode::FAILURE;
    }
    let 出力ルート = コード健康診断の出力ルート::fromリポジトリのルート();
    let アセットルート = match コピーの準備::try_アセットを一時コピーする() {
        Ok(ソースルート) => ソースルート,
        Err(エラー) => {
            eprintln!("[xtask] アセットの一時コピーに失敗した: {エラー}");
            return ExitCode::FAILURE;
        }
    };
    let 実行時アセットルート = 出力ルート.出力先().スモークの実行時形式().このディレクトリ().clone();
    if !crate::アセットのコンパイル::既定を生成する() || !crate::アセットのコンパイル::実行時形式を生成する(&アセットルート, &実行時アセットルート, crate::アセット生成器::世界名::板の世界)
    {
        return ExitCode::FAILURE;
    }

    if !stages::すべてのステージを実行する(&ステージの入力::ステージの入力の原本::new(実行時アセットルート)) {
        return ExitCode::FAILURE;
    }

    println!("[xtask] smoke成功: 検証層の検査・ピクセル判定・ホットリロードすべて成功で終了した");
    ExitCode::SUCCESS
}
