//! 目録の一辺と高さ格子の一辺が食い違う世界を縁の一致の確認が拒む仕様の回帰テスト。
//!
//! 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「縁の一致」

#![allow(clippy::unwrap_used)]

use blitz_engine::{チャンク一辺, チャンク座標};
use blitz_math::メートル;
use blitz_terrain_bake::{高さ格子, 高さ格子諸元};

use crate::テストツール::縁の一致test準備::格子をファイルへ書いたソース一覧;
use crate::{checkソースの高さ格子の重なり帯が一致すること, チャンクの高さ格子, 縁の一致の確認Error};

fn calc高さ格子(一辺メートル: f32) -> チャンクの高さ格子 {
    let 諸元 = 高さ格子諸元::try_new(2, 1, 一辺メートル).unwrap();
    let 格子点数 = usize::try_from(諸元.保存辺長()).unwrap().pow(2);
    チャンクの高さ格子::new(チャンク座標::new(3, -2), 高さ格子::try_new(諸元, vec![メートル::new(0.0); 格子点数]).unwrap())
}

#[test]
fn 目録と高さ格子の一辺が違えば座標つきで拒む() {
    let 一辺 = チャンク一辺::try_new(256.0).unwrap();
    let ソース一覧 = 格子をファイルへ書いたソース一覧("目録と高さ格子の一辺が違う", &[calc高さ格子(100.0)]);
    let 結果 = checkソースの高さ格子の重なり帯が一致すること(一辺, &ソース一覧);
    assert!(matches!(
        結果,
        Err(縁の一致の確認Error::チャンク一辺不一致 {
            目録: 256.0, 高さ格子: 100.0, x: 3, z: -2
        })
    ));
}
