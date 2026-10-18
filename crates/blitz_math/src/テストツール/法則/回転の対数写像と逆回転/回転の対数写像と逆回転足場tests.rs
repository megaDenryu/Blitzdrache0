//! 許容差を決めるための計測。誤差を書き出すだけであり、非有限な誤差は無限大として書き出す。

use super::*;

#[test]
fn 許容差ごとの最大誤差を測る() {
    let 最大誤差 = calc最大誤差([calc対数写像の誤差(), calc負の実部の対数写像の誤差()].into_iter());
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_math/src/テストツール/法則/回転の対数写像と逆回転.rs", "対数写像の許容差", 最大誤差);
    let 最大誤差 = calc最大誤差([calc微小回転の誤差()].into_iter());
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_math/src/テストツール/法則/回転の対数写像と逆回転.rs", "微小回転の許容差", 最大誤差);
    let 最大誤差 = calc最大誤差([calc逆回転の誤差()].into_iter());
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_math/src/テストツール/法則/回転の対数写像と逆回転.rs", "逆回転の許容差", 最大誤差);
    let 最大誤差 = calc最大誤差(回した逆慣性の見本一覧().iter().map(calc回した逆慣性の誤差));
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_math/src/テストツール/法則/回転の対数写像と逆回転.rs", "回した逆慣性の許容差", 最大誤差);
}

fn calc最大誤差(誤差一覧: impl Iterator<Item = f32>) -> f32 {
    誤差一覧.fold(0.0, |最大, 誤差| if 誤差.is_finite() { 最大.max(誤差) } else { f32::INFINITY })
}
