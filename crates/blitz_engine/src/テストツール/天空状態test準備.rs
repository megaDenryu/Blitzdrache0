//! @explain 天空状態の導出の回帰テストが共有する準備。時刻から既定の設定で天空状態を導く。

#![allow(clippy::unwrap_used)]

use blitz_math::大域秒;

use crate::sky::{try_calc天空状態, 天空状態, 空と太陽の設定};
use crate::time::世界時刻;

/// @purpose 一日の秒数。代表時刻を「何時」で書くための換算に使う。
pub(crate) const 一時間の秒数: f64 = 3_600.0;
pub(crate) const 一日の秒数: f64 = 86_400.0;

pub(crate) fn calc時刻の天空状態(時: f64) -> 天空状態 {
    let 時刻 = 世界時刻::try_new(大域秒::new(時 * 一時間の秒数)).unwrap();
    try_calc天空状態(時刻, &空と太陽の設定::default()).unwrap()
}

pub(crate) fn 秒で導出する(秒数: f64) -> 天空状態 {
    let 時刻 = 世界時刻::try_new(大域秒::new(秒数)).unwrap();
    try_calc天空状態(時刻, &空と太陽の設定::default()).unwrap()
}
