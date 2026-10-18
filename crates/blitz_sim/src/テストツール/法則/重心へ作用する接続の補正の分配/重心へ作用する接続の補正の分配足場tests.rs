//! 段階Bが許容差を確定するために使う計測。

use super::*;

#[test]
fn 許容差ごとの最大誤差を測る() {
    let 最大誤差 = calc補正の並進の誤差().into_iter().fold(0.0_f32, |最大, 誤差| if 誤差.is_finite() { 最大.max(誤差) } else { f32::INFINITY });
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_sim/src/テストツール/法則/重心へ作用する接続の補正の分配.rs", "補正の分配が許す幅", 最大誤差);
}
