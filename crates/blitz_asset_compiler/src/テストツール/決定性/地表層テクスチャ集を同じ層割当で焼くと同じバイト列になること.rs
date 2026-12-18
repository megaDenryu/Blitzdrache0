//! @purpose @contract 地表層テクスチャ集の焼きの決定性の回帰テスト。担当するのは、同じ層割当で2度焼いたバイト列が一致することである。
//! 前提: `cargo xtask gen-source-assets`で生成済みのassets/surface_layer_textures/の4枚のタイルを読む。

#![allow(clippy::unwrap_used)]

use crate::テストツール::地表層テクスチャ集test準備::焼く;
use crate::地表材質の層割当;

#[test]
fn 同じ層割当で2度焼いたバイト列は一致する() {
    let 一度目 = 焼く(&地表材質の層割当::default()).unwrap();
    let 二度目 = 焼く(&地表材質の層割当::default()).unwrap();
    assert_eq!(一度目, 二度目);
}
