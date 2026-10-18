//! 梱包工程の検証の検査。係数・特徴ビット・スロットの整合をレコードを作った直後に確かめることを固定する。

#![allow(clippy::unwrap_used)]

use crate::error::{レンダラーError, 材質資源表Error};
use crate::vulkan::材質変種::シェーディングモデル種別;
use crate::vulkan::材質資源表::資源表世代id::資源表世代ID;
use crate::vulkan::材質資源表::資源表世代の構築::try_資源表世代を構築する;
use crate::vulkan::材質資源表::{大域材質id::大域材質ID, 梱包対象材質::梱包対象材質};

use super::材質資源表の供給元test準備::検査用供給元;
use super::材質資源表の梱包材料test準備::余裕のあるレイアウト容量;

#[test]
fn 範囲外の係数を型付きの失敗にする() {
    let mut 供給元 = 検査用供給元::常に成功する();
    let 材質一覧 = [梱包対象材質::new(
        大域材質ID::new(1),
        シェーディングモデル種別::標準金属粗さPBR,
        [1.0, 1.0, 1.0, 1.0],
        1.5,
        0.5,
        [None, None, None, None, None, None, None, None],
        [1.0; 4],
    )];
    let 結果 = try_資源表世代を構築する(&mut 供給元, 資源表世代ID::最初(), 余裕のあるレイアウト容量(), &材質一覧);
    assert!(matches!(結果, Err(レンダラーError::材質資源表不正(材質資源表Error::係数の範囲外 { 材質id: 1, .. }))));
}
