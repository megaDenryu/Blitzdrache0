//! @purpose テクスチャ格納形式とブロック格子の回帰テストが段の寸法をその場で書くための準備。

#![allow(clippy::unwrap_used)]

use crate::テクスチャの格納::縮小段の寸法;

/// @purpose @explain 検査が段の寸法をその場で書くための短い補助関数。零の軸を書いた検査はここで落ちる。
pub(crate) fn 寸法(幅: u32, 高さ: u32) -> 縮小段の寸法 {
    縮小段の寸法::try_new(幅, 高さ).unwrap()
}
