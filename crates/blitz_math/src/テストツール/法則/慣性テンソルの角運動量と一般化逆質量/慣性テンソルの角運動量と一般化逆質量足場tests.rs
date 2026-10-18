//! 許容差を決めるための計測。誤差を書き出すだけであり、非有限な誤差は無限大として書き出す。

use super::*;

#[test]
fn 許容差ごとの最大誤差を測る() {
    let 最大誤差 = calc最大誤差(calc回した軸の角運動量の誤差().into_iter());
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_math/src/テストツール/法則/慣性テンソルの角運動量と一般化逆質量.rs", "回した軸の角運動量の許容差", 最大誤差);
}

fn calc最大誤差(誤差一覧: impl Iterator<Item = f32>) -> f32 {
    誤差一覧.fold(0.0, |最大, 誤差| if 誤差.is_finite() { 最大.max(誤差) } else { f32::INFINITY })
}
