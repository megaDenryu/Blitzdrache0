//! 性能計測系コマンドの割り当て。command_catalogの`benchmark`分類と同じ範囲(固定の場面・
//! 大規模世界・原点移動・地形段の一括計測など全体計測の10件と、固定の場面のパスの並びの照合の1件)を担当する。

use std::process::ExitCode;

use crate::{bench, lodのひび割れ, m10_bench, m11_soak, ow3_dod, ゲームのパスの並びの照合, 原点移動の不変性, 大規模世界の計測, 描画対象数の計測, 遠景};

pub(super) fn 性能計測コマンドを割り当てる(名前: &str, 引数一覧: &[String]) -> Option<ExitCode> {
    match 名前 {
        "bench" => Some(bench::固定の場面を計測する(引数一覧)),
        "pass-order" => Some(ゲームのパスの並びの照合::ゲームのパスの並びを照合する(引数一覧)),
        "bench-display-timing" => Some(bench::実表示計測つきで実行する()),
        "m10-bench" => Some(m10_bench::流体試作を計測する()),
        "m11-soak" => Some(m11_soak::連続実行のメモリ推移を計測する()),
        "object-bench" => Some(描画対象数の計測::対象数別に性能を計測する()),
        "origin-invariance" => Some(原点移動の不変性::原点移動の不変性を確認する()),
        "lod-crack" => Some(lodのひび割れ::地形段差の継ぎ目を確認する()),
        "large-world-bench" => Some(大規模世界の計測::大規模世界の固定経路を計測する(引数一覧)),
        "distant-view" => Some(遠景::遠景を撮影して判定する(引数一覧)),
        "ow3-dod" => Some(ow3_dod::原点移動と地形段を一括計測する()),
        _ => None,
    }
}
