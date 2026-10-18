//! 許容差を決めるための計測。誤差を書き出すだけであり、非有限な誤差は無限大として書き出す。

use super::*;

#[test]
fn 許容差ごとの最大誤差を測る() {
    let 最大誤差 = calc最大誤差(回す順の見本一覧().iter().flat_map(calc回す順の誤差));
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_math/src/テストツール/法則/回転の角度の組の回す順と特異点.rs", "回す順の向きの許容差", 最大誤差);
    let 最大誤差 = calc最大誤差(特異点の見本一覧().iter().flat_map(calc特異点の誤差));
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_math/src/テストツール/法則/回転の角度の組の回す順と特異点.rs", "特異点の向きの許容差", 最大誤差);
}

fn calc最大誤差(誤差一覧: impl Iterator<Item = f32>) -> f32 {
    誤差一覧.fold(0.0, |最大, 誤差| if 誤差.is_finite() { 最大.max(誤差) } else { f32::INFINITY })
}
