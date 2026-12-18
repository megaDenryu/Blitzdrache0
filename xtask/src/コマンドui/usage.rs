//! @explain `cargo xtask`の人間向けコマンド一覧の表示。担当するのは並べる順序と枠組みだけであり、
//! 各コマンドの日本語名・説明文の正本は`コマンドカタログ`が持つ。
//! 引数なしで呼ばれたときと未知のコマンドのときに表示する。

use super::コマンドカタログ;

pub(crate) fn print使い方() {
    println!("使い方: cargo xtask <コマンド>");
    println!();
    println!("コマンド一覧:");
    for 項目 in コマンドカタログ::全件() {
        println!("{}", 項目.全文());
    }
    println!();
    println!("番号または矢印キーで選んで実行したいときは cargo xtask menu を使う。");
}
