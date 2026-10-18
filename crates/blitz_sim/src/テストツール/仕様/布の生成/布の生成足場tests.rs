//! 布の生成の静止長の誤差を書き出す足場テスト。表明を持たない。

use super::calc静止長の誤差;

#[test]
fn 誤差を書き出す() {
    eprintln!("計測 crates/blitz_sim/src/テストツール/仕様/布の生成.rs 静止長の許容差 最大誤差 {:e}", calc静止長の誤差());
}
