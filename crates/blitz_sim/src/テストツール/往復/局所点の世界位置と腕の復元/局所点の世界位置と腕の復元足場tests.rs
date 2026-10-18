//! 段階Bが許容差を確定するために使う計測。

use super::*;

const ファイルのパス: &str = "crates/blitz_sim/src/テストツール/往復/局所点の世界位置と腕の復元.rs";

#[test]
fn 許容差ごとの最大誤差を測る() {
    let 隔たり = calc回転と平行移動の式からの隔たり();
    let 高さの誤差 = calc倍精度で評価した高さの誤差();
    eprintln!("計測 {} {} 最大誤差 {:e}", ファイルのパス, "回転と平行移動の式からの隔たりが許す幅", if 隔たり.is_finite() { 隔たり } else { f32::INFINITY });
    eprintln!("計測 {} {} 最大誤差 {:e}", ファイルのパス, "倍精度で評価した高さが許す幅", if 高さの誤差.is_finite() { 高さの誤差 } else { f64::INFINITY });
}
