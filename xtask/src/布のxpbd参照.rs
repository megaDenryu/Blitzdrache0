//! @explain @purpose XPBD共通拘束基盤の実装順3(Issue #36)の検収入口。布の構造とせん断の距離拘束を本来のXPBD(グラフ彩色)で解くGPUの経路を、
//! 同じ初期条件・同じ刻み数・同じ反復回数のCPUの参照計算(正典式)と突き合わせ、あわせて布の1刻みのGPU時間を採る。
//!
//! 布は自己衝突に触れない32x32の格子であり、床にも触れない高さから吊るした題材(アプリの`--cloth-xpbd-reference`)をコンプライアンス0(硬い)と
//! 有限の値の2条件で、同じ布の下端の1粒子を床の下(y=−0.01メートル)の目標へ固定した題材(`--cloth-xpbd-reference-below-floor`)を
//! コンプライアンス0の1条件で走らせる。3つ目の条件は、床の後の目標拘束の最終の成立が無いとその粒子が床の高さに残ってCPUと0.01メートル食い違う回帰を検出する
//! (Issue #37のcodexレビューの是正)。曲げ拘束(Issue #38)は垂直に吊るした平らな布では働かないため、同じ高さに水平に敷いた布を縁で固定して硬い曲げと柔らかい曲げの
//! 2条件、二辺で固定した1条件、一点で固定した1条件を足す(`--cloth-xpbd-reference-shape`と`--cloth-xpbd-reference-bending`)。
//! 判定は6つである。検証層の指摘が0件であること、読み戻した位置と乗数がすべて有限であること、
//! CPUの参照計算との位置と乗数(距離・目標・曲げ)の最大差が許容差に収まること、参照計算が自己衝突の条件へ入っていないこと(差の行が在ること)、
//! 布のパスの標本数が直近の標本数に満ちていること、布の1刻みのGPU時間の合計がシミュレーションの枠(`_doc/計画/評価軸.md` 3.1の3.0ミリ秒)に収まることである。
//! 描く世界は「群が両方の視錐台の外にある世界」(`instance_all_culled`)である。条件の台帳は`conditions`、判定の中身は`judgment`、行の読み取りは`parse`にある。

#[path = "布のxpbd参照/conditions.rs"]
mod conditions;
#[path = "布のxpbd参照/error.rs"]
mod error;
#[path = "布のxpbd参照/gpu時間.rs"]
mod gpu時間;
#[path = "布のxpbd参照/judgment.rs"]
mod judgment;
#[path = "布のxpbd参照/parse.rs"]
mod parse;
#[path = "布のxpbd参照/参照比較の観測def.rs"]
mod 参照比較の観測def;

use blitz_file::絶対ファイルパス;
use std::process::ExitCode;

use error::布のXPBD参照比較の検収Error;

use crate::acceptance::{描画フレーム数, 描画検収の実行環境, 検収の1回の実行, 検収の実行名, 検収シーン名};
use crate::verify::コード健康診断の出力ルート;
use crate::植生の実行;

const シーン: 検収シーン名 = 検収シーン名::new("instance_all_culled");
/// @purpose @coupled 突き合わせる刻み数。長い実行では単精度の演算順の差が力学で増幅されるため短くする(`xpbd-solver-bench`の比較の刻み数10と同じ桁)。
const 比較のフレーム数: 描画フレーム数 = 描画フレーム数::new(12);
/// @external @purpose GPU時間の直近の標本(60フレーム)が満ちる枚数。
const 計測のフレーム数: 描画フレーム数 = 描画フレーム数::new(120);
const 共通の引数: [&str; 1] = ["--no-post"];
pub fn 布のxpbd参照比較を確認する() -> ExitCode {
    match try_検収する(&コード健康診断の出力ルート::fromリポジトリのルート()) {
        Ok(要約) => {
            println!("[xtask] cloth-xpbd-reference成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] cloth-xpbd-reference失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_検収する(出力ルート: &コード健康診断の出力ルート) -> Result<String, 布のXPBD参照比較の検収Error> {
    if !crate::ソースアセットの生成::検証用ソースアセットを生成して成否を返す() || !crate::アセットのコンパイル::植生世界を既定で生成する() {
        return Err(布のXPBD参照比較の検収Error::検証用アセットを生成できなかった);
    }
    let 実行環境 = 植生の実行::try_植生世界の実行環境を作る(出力ルート, 出力ルート.出力先().布の拘束の基準解の検収().このディレクトリ().clone())?;
    let シェーダー入口 = crate::シェーダーのコピー::try_一時コピーを作る(出力ルート.出力先().布の拘束の基準解の検収のシェーダー().このディレクトリ()).map_err(布のXPBD参照比較の検収Error::シェーダーの一時コピーを作れなかった)?;

    let mut 要約 = Vec::new();
    for (名前, 引数) in conditions::参照比較の条件一覧 {
        let 実行 = try_報告を採る(&実行環境, 名前, &シェーダー入口, 比較のフレーム数, 引数)?;
        let 観測 = parse::try_参照比較を読む(実行.報告())?;
        judgment::check参照比較(名前, &観測)?;
        要約.push(観測.要約(名前));
    }
    let 実行 = try_報告を採る(&実行環境, "gpu_time", &シェーダー入口, 計測のフレーム数, &["--cloth", "--report-gpu-times"])?;
    let 一刻み = gpu時間::try_布の一刻みを読む(実行.報告())?;
    judgment::try_一刻みのgpu時間を判定する(&一刻み)?;
    要約.push(一刻み.要約());
    Ok(要約.join("。"))
}

fn try_報告を採る(
    実行環境: &描画検収の実行環境, 名前: &str, シェーダー入口: &絶対ファイルパス, フレーム数: 描画フレーム数, 追加引数: &[&str]
) -> Result<検収の1回の実行, 布のXPBD参照比較の検収Error> {
    let mut 引数 = 共通の引数.to_vec();
    引数.extend_from_slice(追加引数);
    let 実行 = 実行環境.try_描いて読み戻す(検収の実行名::try_new(名前)?, &植生の実行::植生世界の起動指定を組み立てる(シーン, フレーム数, シェーダー入口, &引数))?;
    実行.報告().画面へ流す();
    Ok(実行)
}
