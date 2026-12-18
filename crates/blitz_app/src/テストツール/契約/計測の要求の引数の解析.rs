//! @explain @coupled XPBDの並列方式の計測の起動引数を、起動の引数の解析の境界から確認する。
//! 確認するのは、要求の引数が無ければ計測の要求にならないこと、方式とグラフを読み数は既定を持つこと、数を指定できること、方式かグラフが無ければ失敗することである。
//! 参照: 引数の形はクレートの外(xtask)との約束であり、起動の引数の解析を境界として宣言している(`テストツール.rs`)。

use blitz_render::xpbdソルバーの計測::XPBD並列方式;

use crate::cli::{XPBD並列方式計測の指定, XPBD計測のグラフKind, try_parse引数, 起動要求};
use crate::error::起動Error;

fn 解析する(語: &[&str]) -> Result<起動要求, 起動Error> {
    let 引数一覧: Vec<String> = 語.iter().map(|語| (*語).to_string()).collect();
    try_parse引数(&引数一覧)
}

fn 計測の指定を読む(語: &[&str]) -> XPBD並列方式計測の指定 {
    match 解析する(語) {
        Ok(起動要求::XPBD並列方式計測(指定)) => 指定,
        Ok(他) => panic!("読めるはず: 要求の種別{}", 他.呼び名()),
        Err(エラー) => panic!("読めるはず: {エラー}"),
    }
}

#[test]
fn 要求の引数が無ければ見分けない() {
    match 解析する(&["--xpbd-method", "atomic"]) {
        Ok(起動要求::ゲーム実行(_)) => {}
        Ok(他) => panic!("通常の起動になるはず: 要求の種別{}", 他.呼び名()),
        Err(エラー) => panic!("通常の起動になるはず: {エラー}"),
    }
}

#[test]
fn 方式とグラフを読み数は既定を持つ() {
    let 指定 = 計測の指定を読む(&["--report-xpbd-solver-bench", "--xpbd-method", "coloring", "--xpbd-graph", "irregular"]);
    assert_eq!(指定.方式, XPBD並列方式::グラフ彩色);
    assert_eq!(指定.グラフ, XPBD計測のグラフKind::不規則);
    assert_eq!((指定.反復回数, 指定.刻み数, 指定.点の数, 指定.比較の刻み数), (4, 240, 1024, 10));
}

#[test]
fn 数を指定でき方式かグラフが無ければ失敗する() {
    let 指定 = 計測の指定を読む(&[
        "--report-xpbd-solver-bench",
        "--xpbd-method",
        "two-stage",
        "--xpbd-graph",
        "grid",
        "--xpbd-iterations",
        "8",
        "--xpbd-steps",
        "10",
        "--xpbd-points",
        "256",
        "--xpbd-compare-steps",
        "3",
    ]);
    assert_eq!((指定.反復回数, 指定.刻み数, 指定.点の数, 指定.比較の刻み数), (8, 10, 256, 3));
    assert!(解析する(&["--report-xpbd-solver-bench", "--xpbd-method", "atomic"]).is_err());
    assert!(解析する(&["--report-xpbd-solver-bench", "--xpbd-method", "fast", "--xpbd-graph", "grid"]).is_err());
    assert!(解析する(&["--report-xpbd-solver-bench", "--xpbd-method", "atomic", "--xpbd-graph", "grid", "--xpbd-steps", "0"]).is_err());
}
