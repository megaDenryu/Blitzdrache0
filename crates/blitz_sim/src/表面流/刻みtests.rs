//! 表面流CPU参照計算の下流移動と非負性を固定する。質量保存は`テストツール/法則/表面流の総液量の保存.rs`が固定する。

#![allow(clippy::unwrap_used)]

use super::{表面流の計算条件, 表面流状態};
use crate::テストツール::表面流の刻みtest準備::仕様;

#[test]
fn 重力接線方向の隣接セルへ液膜が移る() {
    let 初期 = 表面流状態::empty(&仕様()).try_with液膜([2, 2], 1.0).unwrap();
    let 次 = 初期.try_一ステップ進める(&仕様()).unwrap();
    assert!(次.try_セル([2, 3]).unwrap().液膜厚さ() > 0.0);
    assert!(次.try_セル([2, 2]).unwrap().液膜厚さ() < 1.0);
}

#[test]
fn 大きな時間刻みでも液膜厚さは負にならない() {
    let 仕様 = 表面流の計算条件::try_new([3, 3], 0.1, 1.0, [100.0, 100.0], 1.0).unwrap();
    let 初期 = 表面流状態::empty(&仕様).try_with液膜([1, 1], 1.0).unwrap();
    let 次 = 初期.try_一ステップ進める(&仕様).unwrap();
    for 行 in 0..3 {
        for 列 in 0..3 {
            assert!(次.try_セル([列, 行]).unwrap().液膜厚さ() >= 0.0);
        }
    }
}
