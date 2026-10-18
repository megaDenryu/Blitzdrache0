//! 硬い曲げの収束の比較の誤差を書き出す足場テスト。表明を持たない。

use super::{calc線の収束の誤差, calc面の収束の誤差};

const ファイル: &str = "crates/blitz_sim/src/テストツール/法則/硬い曲げの収束.rs";

#[test]
fn 誤差を書き出す() {
    eprintln!("計測 {ファイル} 静止角への収束の許容差 最大誤差 {:e}", calc線の収束の誤差().0.max(calc面の収束の誤差().0));
}
