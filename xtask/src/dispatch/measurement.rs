//! 律速切り分け計測系コマンドの割り当て。command_catalogの`measurement`分類と同じ範囲
//! (影・間接照明・深度プリパス・ストリーミング・XPBDの並列方式など条件別の切り分け計測8件)を担当する。

use std::process::ExitCode;

use crate::{depth_prepass_cost, ow4_bench, xpbdソルバーの計測, ストリーミングの計測, 影の探針, 影の欠落, 逆向き深度, 間接照明の費用};

pub(super) fn 律速切り分け計測コマンドを割り当てる(名前: &str, 引数一覧: &[String]) -> Option<ExitCode> {
    match 名前 {
        "ow4-bench" => Some(ow4_bench::植生密度別に性能を計測する(引数一覧)),
        "shadow-probe" => Some(影の探針::影の律速切り分けを計測する(引数一覧)),
        "indirect-cost" => Some(間接照明の費用::間接照明費用を計測する(引数一覧)),
        "depth-prepass-cost" => Some(depth_prepass_cost::深度プリパス費用を計測する(引数一覧)),
        "reverse-depth" => Some(逆向き深度::反転深度を撮影して判定する(引数一覧)),
        "shadow-loss" => Some(影の欠落::影の欠落を計測する(引数一覧)),
        "streaming-bench" => Some(ストリーミングの計測::ストリーミング経路の資源を計測する(引数一覧)),
        "xpbd-solver-bench" => Some(xpbdソルバーの計測::xpbd並列方式を計測する(引数一覧)),
        _ => None,
    }
}
