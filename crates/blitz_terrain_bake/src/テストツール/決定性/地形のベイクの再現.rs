//! @explain @contract 地形のベイクの決定性の回帰テスト。担当するのは、同じ格子から二度焼いた実行時バイト列が一致することである。

#![allow(clippy::unwrap_used)]

use blitz_engine::{try_シーンを実行時形式へ格納する, チャンク座標};

use crate::テストツール::地形test準備::シーンを焼く;

#[test]
fn 同じ格子から二度焼いた実行時バイト列が一致する() {
    let 座標 = チャンク座標::new(1, -2);
    let 一回目 = try_シーンを実行時形式へ格納する(&シーンを焼く(座標)).unwrap();
    let 二回目 = try_シーンを実行時形式へ格納する(&シーンを焼く(座標)).unwrap();
    assert_eq!(一回目, 二回目);
}
