//! @explain @see 地表材質の重み格子ファイルの読み込みの仕様の回帰テスト。
//!
//! 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「地表材質の重み格子ファイル」

#![allow(clippy::unwrap_used)]

use crate::テストツール::地表材質の重み格子test準備::{calc非対称な格子, 一辺};
use crate::地表材質の重み格子エラー;

#[test]
fn 重み格子は高さ格子と標本数が食い違えば拒まれる() {
    let 格子 = calc非対称な格子();
    assert!(格子.check高さ格子の格子点数との一致(一辺).is_ok());
    assert!(matches!(格子.check高さ格子の格子点数との一致(一辺 + 1), Err(地表材質の重み格子エラー::高さ格子と標本数が食い違う { .. })));
}
