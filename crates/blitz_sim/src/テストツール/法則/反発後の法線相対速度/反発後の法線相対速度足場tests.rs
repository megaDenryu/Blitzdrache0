//! 段階Bが許容差を確定するために使う計測。

use super::*;

#[test]
fn 許容差ごとの最大誤差を測る() {
    let 誤差 = calc反発後の法線相対速度の誤差();
    let 最大誤差 = if 誤差.is_finite() { 誤差 } else { f32::INFINITY };
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_sim/src/テストツール/法則/反発後の法線相対速度.rs", "反発則の速度が許す幅", 最大誤差);
}
