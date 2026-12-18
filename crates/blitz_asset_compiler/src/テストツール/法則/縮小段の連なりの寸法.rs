//! @see 縮小段の連なりの寸法の法則の回帰テスト。
//!
//! 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「テクスチャの焼き方」

#![allow(clippy::unwrap_used)]

use blitz_engine::テクスチャデータ;

use crate::try_calc_srgbの色としての縮小段の連なり;

#[test]
fn 縮小段の連なりの寸法は原寸から1x1まで半分ずつ並ぶ() {
    let 段 = テクスチャデータ { 幅: 8, 高さ: 2, rgba8: vec![64; 8 * 2 * 4] };
    let 全段 = try_calc_srgbの色としての縮小段の連なり(&段).unwrap();
    let 寸法一覧: Vec<(u32, u32)> = 全段.iter().map(|段| (段.幅, 段.高さ)).collect();
    assert_eq!(寸法一覧, vec![(8, 2), (4, 1), (2, 1), (1, 1)]);
}
