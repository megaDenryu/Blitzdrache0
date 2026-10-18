//! 律速切り分け計測系コマンドの割り当て。command_catalogの`measurement`分類と同じ範囲
//! (植生の密度・反転深度・ストリーミング・XPBDの並列方式など条件別の切り分け計測4件)を担当する。

use std::process::ExitCode;

use crate::{ow4_bench, xpbdソルバーの計測, ストリーミングの計測, 逆向き深度};

pub(super) fn 律速切り分け計測コマンドを割り当てる(名前: &str, 引数一覧: &[String]) -> Option<ExitCode> {
    match 名前 {
        "ow4-bench" => Some(ow4_bench::植生密度別に性能を計測する(引数一覧)),
        "reverse-depth" => Some(逆向き深度::反転深度を撮影して判定する(引数一覧)),
        "streaming-bench" => Some(ストリーミングの計測::ストリーミング経路の資源を計測する(引数一覧)),
        "xpbd-solver-bench" => Some(xpbdソルバーの計測::xpbd並列方式を計測する(引数一覧)),
        _ => None,
    }
}
