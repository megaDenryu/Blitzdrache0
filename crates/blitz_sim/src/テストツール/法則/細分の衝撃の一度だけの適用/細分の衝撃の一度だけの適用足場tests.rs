//! 段階Bが許容差を確定するために使う計測。

use super::*;

#[test]
fn 許容差ごとの最大誤差を測る() {
    let 誤差 = calc衝撃の速度の誤差();
    let 最大誤差 = if 誤差.is_finite() { 誤差 } else { f32::INFINITY };
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_sim/src/テストツール/法則/細分の衝撃の一度だけの適用.rs", "衝撃の重複が見える速度の幅", 最大誤差);
}
