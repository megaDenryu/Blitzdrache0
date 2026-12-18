//! @purpose @see BC1の符号化の決定性の回帰テスト。同じ入力から同じバイト列が出る。
//!
//! 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「テクスチャの焼き方」

#![allow(clippy::unwrap_used)]

use crate::try_rgba8の縮小段をbc1のバイト列へ符号化する;
use crate::テストツール::bc1の符号化test準備::calc縦縞の段;

#[test]
fn 同じ縮小段をブロック圧縮すると同じバイト列になる() {
    let 段 = calc縦縞の段(16, 16);
    let 一度目 = try_rgba8の縮小段をbc1のバイト列へ符号化する(&段).unwrap();
    let 二度目 = try_rgba8の縮小段をbc1のバイト列へ符号化する(&段).unwrap();
    assert_eq!(一度目, 二度目);
}
