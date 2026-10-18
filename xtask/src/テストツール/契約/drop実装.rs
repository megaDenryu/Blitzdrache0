//! Drop 実装の配置検査が、型引数を付けた書き方でも禁止を抜けさせないことを確かめる。

use crate::conform::drop実装::行がドロップ実装か;

#[test]
fn impl_の型引数を付けた書き方でも_drop_実装の禁止を抜けられない() {
    assert!(行がドロップ実装か("impl Drop for スワップチェーン {"));
    assert!(行がドロップ実装か("impl<'a> Drop for 転送実行環境<'a> {"));
    assert!(!行がドロップ実装か("// impl Drop for は書かない"));
    assert!(!行がドロップ実装か("impl スワップチェーン {"));
}
