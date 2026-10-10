//! 終了時報告から1標本ぶんの値を取り出す工程。受け取るのは終了時報告と実行番号と条件、返すのは区間ごとの分布と方式の観測を持つ標本である。
//!
//! 行の文言は`crates/blitz_app/src/reports/xpbd_solver_bench/lines.rs`の出力と一致させ、GPU時間の表の読み方は
//! `depth_prepass_cost`と同じである(「平均 (p50 X / p95 Y / 標本N)」)。方式の観測の行は「見出し 鍵=値 鍵=値 …」の形である。
//! 積むはずの区間が欠けていたら失敗にする。「測ろうとした方式と実際に走った方式が違う」ことを意味するためである。

mod observation;

use super::intervals;
use super::record::一標本;
use super::schedule::{周回の位置, 実行条件};
use crate::acceptance::{判定の名前, 報告の区画, 報告の行, 検収Error, 終了時報告};
use crate::depth_prepass_cost::parse::frame_samples;
use crate::depth_prepass_cost::record::区間の分布;
use crate::report_heading::報告の見出し;
use crate::report_line_key::{報告の行の鍵, 鍵に値が結ばれる形};

const 表の見出し: 報告の見出し = 報告の見出し::from定数("パス別GPU時間");
const 中央値の鍵: 報告の行の鍵 = 報告の行の鍵::from定数("p50");
const 第95百分位の鍵: 報告の行の鍵 = 報告の行の鍵::from定数("p95");
const 標本数の鍵: 報告の行の鍵 = 報告の行の鍵::from定数("標本");

pub(super) fn try_標本を取り出す(報告: &終了時報告, 実行番号: usize, 位置: 周回の位置, 条件: 実行条件) -> Result<一標本, 検収Error> {
    let 表 = 報告.try_見出しの区画(表の見出し)?;
    let mut 区間別 = Vec::new();
    for 区間名 in intervals::全区間一覧(条件.方式) {
        区間別.push(try_区間を読む(&表, 区間名, &条件.名前())?);
    }
    let 生標本 = frame_samples::try_読む(報告, &条件.名前())?;
    Ok(一標本 {
        実行番号,
        周回番号: 位置.周回番号,
        順序位置: 位置.順序位置,
        条件,
        区間別,
        観測: observation::try_方式の観測を読む(報告)?,
        窓の標本数: 生標本.窓の標本数,
        フレーム別の値一覧: 生標本.生値一覧,
    })
}

fn try_区間を読む(表: &報告の区画, 区間名: &str, 条件名: &str) -> Result<区間の分布, 検収Error> {
    let 接頭辞 = 報告の見出し::from組み立てた文字列(format!("{区間名}:"));
    let Ok(行) = 表.try_接頭辞の行(&接頭辞) else {
        return Err(判定の名前::from組み立てた文字列(format!("{条件名}のパス別GPU時間の表の区間{区間名}")).あるはずのものが無い破れ().into());
    };
    try_分布を読む(行, 区間名)
}

fn try_分布を読む(行: &報告の行, 区間名: &str) -> Result<区間の分布, 検収Error> {
    let 平均の鍵 = 報告の行の鍵::from組み立てた文字列(format!("{区間名}:"));
    Ok(区間の分布 {
        平均ミリ秒: 行.try_鍵に結ばれた数(&平均の鍵, 鍵に値が結ばれる形::次の語が値である)?,
        p50ミリ秒: 行.try_鍵に結ばれた数(&中央値の鍵, 鍵に値が結ばれる形::この文字列で終わる語の次が値である)?,
        p95ミリ秒: 行.try_鍵に結ばれた数(&第95百分位の鍵, 鍵に値が結ばれる形::この文字列で終わる語の次が値である)?,
        標本数: 行.try_鍵に結ばれた語から数字だけを読む(&標本数の鍵, 鍵に値が結ばれる形::この文字列に続く残りが値である)?,
    })
}
