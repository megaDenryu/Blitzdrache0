//! 段階Bが許容差を確定するために使う計測。非有限な誤差は無限大として出力する。

use super::*;

#[test]
fn 許容差ごとの最大誤差を測る() {
    let 誤差 = calc格子点の高さの誤差();
    let 最大誤差 = if 誤差.is_finite() { 誤差 } else { f32::INFINITY };
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_terrain_bake/src/テストツール/法則/地表の高さの取り出し.rs", "格子点の高さの許容差メートル", 最大誤差);
}
