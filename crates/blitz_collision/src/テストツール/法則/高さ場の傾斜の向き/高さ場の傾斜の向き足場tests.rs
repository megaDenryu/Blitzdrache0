//! 段階Bが許容差を確定するために使う計測。

use super::*;

#[test]
fn 許容差ごとの最大誤差を測る() {
    let 最大誤差 = [calc法線の長さの誤差(), calc法線と接線の内積の絶対値(), calc東の接線の誤差()].into_iter().fold(0.0, 非数を通す最大);
    eprintln!("計測 {} {} 最大誤差 {:e}", "crates/blitz_collision/src/テストツール/法則/高さ場の傾斜の向き.rs", "許容差", 最大誤差);
}
