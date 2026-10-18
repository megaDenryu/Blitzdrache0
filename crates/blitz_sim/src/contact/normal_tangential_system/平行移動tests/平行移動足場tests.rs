//! 法線と接線の連立方程式の平行移動の法則の比較の誤差を書き出す足場テスト。表明を持たない。

use super::calc遠くと原点の付近の相対誤差;
use crate::テストツール::浮動小数点の許容差test準備::最大の誤差;

const ファイル: &str = "crates/blitz_sim/src/contact/normal_tangential_system/平行移動tests.rs";

#[test]
fn 誤差を書き出す() {
    let (誤差一覧, _) = calc遠くと原点の付近の相対誤差();
    eprintln!("計測 {ファイル} 乗数の増分の相対誤差の許容差 最大誤差 {:e}", 最大の誤差(&誤差一覧));
}
