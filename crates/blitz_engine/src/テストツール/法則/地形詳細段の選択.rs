//! @purpose @contract 地形詳細段の選択の法則の回帰テスト。担当するのは、選択が緩和を通して隣り合う常駐チャンクの段差を1以下にすることである。

#![allow(clippy::unwrap_used)]

use blitz_math::大域メートル;
use blitz_render::地形詳細段;

use crate::テストツール::地形詳細段の選択test準備::{一辺, 視点};
use crate::{チャンク座標, 地形LOD選択器, 地形LOD選択設定};

/// @explain 基準距離を格子の一辺より小さくすると、隣り合うチャンクの距離差が1段を超える。緩和を通っていなければこの並びは段差2以上のまま残る。
#[test]
fn 選択は緩和を通して隣接差を1以下にする() {
    let 設定 = 地形LOD選択設定::try_new(大域メートル::new(40.0), 大域メートル::new(1.0), 地形詳細段::from番号(4)).unwrap();
    let mut 選択器 = 地形LOD選択器::try_new(設定, 大域メートル::new(一辺)).unwrap();
    let 常駐: Vec<チャンク座標> = (0..5).map(|x| チャンク座標::new(x, 0)).collect();
    let mut 受け皿 = Vec::new();
    選択器.詳細段を選択する(視点(50.0), &常駐, &mut 受け皿);
    let 詳細段一覧: Vec<u8> = 受け皿.iter().map(|(_, 詳細段)| 詳細段.番号()).collect();
    assert_eq!(詳細段一覧[0], 0, "視点を含むチャンクは最詳細である");
    for 位置 in 1..詳細段一覧.len() {
        let 差 = i32::from(詳細段一覧[位置]) - i32::from(詳細段一覧[位置 - 1]);
        assert!(差.abs() <= 1, "隣接する詳細段の差が1を超えた: {詳細段一覧:?}");
    }
    assert_eq!(詳細段一覧.last().copied(), Some(4), "最も遠いチャンクは最も粗い詳細段になる");
}
