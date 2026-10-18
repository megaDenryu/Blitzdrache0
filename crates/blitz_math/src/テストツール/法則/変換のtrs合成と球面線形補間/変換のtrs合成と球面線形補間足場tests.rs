//! 許容差を決めるための計測。誤差を書き出すだけであり、非有限な誤差は無限大として書き出す。

use super::*;

#[test]
fn 許容差ごとの最大誤差を測る() {
    let 最大誤差 = calc最大誤差(補間の端点の見本一覧().iter().flat_map(calc補間の端点の誤差));
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_math/src/テストツール/法則/変換のtrs合成と球面線形補間.rs", "補間の端点の許容差", 最大誤差);
    let 最大誤差 = calc最大誤差(calc写した点の誤差().into_iter());
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_math/src/テストツール/法則/変換のtrs合成と球面線形補間.rs", "写した点の許容差メートル", 最大誤差);
}

fn calc最大誤差(誤差一覧: impl Iterator<Item = f32>) -> f32 {
    誤差一覧.fold(0.0, |最大, 誤差| if 誤差.is_finite() { 最大.max(誤差) } else { f32::INFINITY })
}
