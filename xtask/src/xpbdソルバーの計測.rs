//! @purpose @explain @contract @see XPBD共通拘束基盤の実装順2(Issue #35)の計測の入口。
//! 担当するのは、ラグランジュ乗数を持つGPUの3つの並列方式(原子加算・グラフ彩色・二段階)を、規則格子と不規則グラフの
//! 2種類の拘束グラフで同じ条件(同じ反復回数・同じ刻み数・同じ加速度の予定)で走らせ、一刻みのGPU時間・収束・CPUの
//! 参照計算との差・再現性・メモリ・計算の発行の回数をフレーム(刻み)別の生値と直近の標本の集約の両方で集めることである。
//!
//! 方式の起動をラテン方陣の回転(グラフごとにABC・BCA・CAB)の順に3周するのは、周回の中の温まりとドリフトが方式に
//! 交絡するためである。1条件が1プロセスであり、プロセスはウインドウを作らずGPUだけを使う。
//!
//! 採用の合否は判定しない(採用規則は設計正本へ人が書く)。機械判定は5つである。検証層の指摘が0件であること、
//! 測れた値がすべて有限であること、報告した分位がフレーム別の生標本から独立に計算し直しても同じ値になること、
//! 3方式すべて(固定小数の整数の原子加算を含む)で同じ入力の2回の実行がビット一致すること、短い実行でのCPUの参照計算との差が
//! 単精度の演算順の違いを覆う許容差に収まることである。
//!
//! 条件を1つも走らせる前にリリースビルドを1度だけ済ませ、そのバイナリの由来を要約と生値へ残す(`crate::リリースビルド`が唯一の入口である)。
//! 参照: `_doc/設計/XPBD共通拘束基盤.md`「判断7」、`_doc/計測/XPBD並列方式_2026-09-02.md`。

#[path = "xpbdソルバーの計測/error.rs"]
mod error;
#[path = "xpbdソルバーの計測/intervals.rs"]
mod intervals;
#[path = "xpbdソルバーの計測/judgment.rs"]
mod judgment;
#[path = "xpbdソルバーの計測/parse.rs"]
mod parse;
#[path = "xpbdソルバーの計測/plan.rs"]
mod plan;
#[path = "xpbdソルバーの計測/record.rs"]
mod record;
#[path = "xpbdソルバーの計測/run.rs"]
mod run;
#[path = "xpbdソルバーの計測/schedule.rs"]
mod schedule;
#[path = "xpbdソルバーの計測/summary.rs"]
mod summary;
#[path = "xpbdソルバーの計測/table.rs"]
mod table;
#[path = "xpbdソルバーの計測/分位点の確認.rs"]
mod 分位点の確認;

use std::process::ExitCode;

use error::XPBDの並列方式の計測Error;

use crate::verify::コード健康診断の出力ルート;

pub(crate) fn xpbd並列方式を計測する(引数一覧: &[String]) -> ExitCode {
    match try_計測する(&コード健康診断の出力ルート::fromリポジトリのルート(), 引数一覧) {
        Ok(要約) => {
            println!("[xtask] xpbd-solver-bench成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] xpbd-solver-bench失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_計測する(出力ルート: &コード健康診断の出力ルート, 引数一覧: &[String]) -> Result<String, XPBDの並列方式の計測Error> {
    let 指定 = plan::try_引数を読む(引数一覧)?;
    let 由来 = crate::リリースビルド::try_計測用に構築する("xpbd-solver-bench").map_err(XPBDの並列方式の計測Error::計測用の構築が失敗した)?;
    let 出力先 = 出力ルート.出力先().拘束の解き方の計測();
    出力先.このディレクトリ().try_ディレクトリを作る().map_err(|誤り| XPBDの並列方式の計測Error::出力先を作れなかった { 誤り })?;

    let 実行環境 = run::計測の実行環境を作る();
    let 並び = schedule::起動の並び(&指定);
    let mut 標本一覧 = Vec::with_capacity(並び.len());
    for (実行番号, (位置, 条件)) in 並び.into_iter().enumerate() {
        let 報告 = run::try_一回走らせる(&実行環境, 出力先, &指定, 条件, 位置, 実行番号)?;
        標本一覧.push(parse::try_標本を取り出す(&報告, 実行番号, 位置, 条件)?);
    }
    judgment::check検証層の指摘が零件であること(&標本一覧)?;
    judgment::check値が有限であること(&標本一覧)?;
    judgment::check報告の分位が生標本から再現されること(&標本一覧)?;
    judgment::check全方式の2回の実行がビット一致すること(&標本一覧)?;
    judgment::check参照計算との差が許容差に収まること(&標本一覧)?;
    record::try_生値を書く(出力先.生値(), &標本一覧, &由来)?;
    record::try_write直近の標本の集約(出力先.直近の標本の集約(), &標本一覧, &由来)?;
    table::print_xpbd並列方式の計測表(&標本一覧);
    Ok(summary::要約を組む(&標本一覧, 出力先.このディレクトリ(), &指定, &由来))
}
