//! 許容差を決めるための計測。誤差を書き出すだけであり、非有限な誤差は無限大として書き出す。

use super::*;

#[test]
fn 許容差ごとの最大誤差を測る() {
    let 最大誤差 = calc最大誤差(度の換算の見本一覧().iter().map(calc度の換算の相対誤差));
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_math/src/テストツール/法則/単位の換算と表現の刻み幅.rs", "度の換算の相対許容差", 最大誤差);
}

fn calc最大誤差(誤差一覧: impl Iterator<Item = f64>) -> f64 {
    誤差一覧.fold(0.0, |最大, 誤差| if 誤差.is_finite() { 最大.max(誤差) } else { f64::INFINITY })
}
