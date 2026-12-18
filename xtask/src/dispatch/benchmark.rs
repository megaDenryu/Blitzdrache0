//! @explain 性能計測系コマンドの割り当て。command_catalogの`benchmark`分類と同じ範囲(固定の場面・
//! 原点移動・地形段差の継ぎ目など全体計測の4件)を担当する。

use std::process::ExitCode;

use crate::{bench, lodのひび割れ, 原点移動の不変性};

pub(super) fn 性能計測コマンドを割り当てる(名前: &str, 引数一覧: &[String]) -> Option<ExitCode> {
    match 名前 {
        "bench" => Some(bench::固定の場面を計測する(引数一覧)),
        "bench-display-timing" => Some(bench::実表示計測つきで実行する()),
        "origin-invariance" => Some(原点移動の不変性::原点移動の不変性を確認する()),
        "lod-crack" => Some(lodのひび割れ::地形段差の継ぎ目を確認する()),
        _ => None,
    }
}
