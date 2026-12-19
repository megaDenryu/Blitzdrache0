//! @explain @see 描画群の個体: チャンクからの移動を、描画束の基準原点と個体の短い移動の和で表す。
//! 参照: `_doc/設計/シーン構造の実装の設計.md` の判断10。

use blitz_design::{MValueObject, M不変Data};
use blitz_engine::{チャンクの基準原点からの許容メートル, 個体配置};
use blitz_math::{メートル, 位置, 大域ワールド位置};
use blitz_prefab_editing_core::ローカル変換;

/// @proof @explain @purpose 描画群の原点とは、同じチャンクの中で形をまとめて描ける範囲の基準点のことである。
/// 3軸の有限な値をビットで持って描画束を検索する。原点を分けるのは描画だけで、保存や当たりの座標は変えない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 描画群の原点([u32; 3]);

impl M不変Data for 描画群の原点 {}
impl MValueObject for 描画群の原点 {}

impl 描画群の原点 {
    pub(crate) fn チャンクの原点からのずれ(self) -> 大域ワールド位置 {
        let [東, 上, 南] = self.0.map(|値| メートル::new(f32::from_bits(値)));
        大域ワールド位置::from局所ワールド位置(位置::new(東, 上, 南))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 描画群の個体 {
    pub(crate) 原点: 描画群の原点,
    pub(crate) 配置: 個体配置,
}

impl M不変Data for 描画群の個体 {}
impl MValueObject for 描画群の個体 {}

impl 描画群の個体 {
    pub(super) fn findローカル変換から(変換: &ローカル変換) -> Option<Self> {
        let 移動 = 変換.位置().境界用xyz配列();
        let 一辺 = チャンクの基準原点からの許容メートル;
        // @explain @contract 端や負の高さも含めて各軸の差を許容以内に収める。すでに収まる位置は従来と同じ原点を使う。
        let 原点 = 移動.map(|値| if 値.abs() <= 一辺 { 0.0 } else { (値 / 一辺).trunc() * 一辺 });
        let 差 = std::array::from_fn(|軸| 移動[軸] - 原点[軸]);
        Some(Self {
            原点: 描画群の原点(原点.map(f32::to_bits)),
            配置: 個体配置::try_new(差, 変換.回転().境界用xyzw配列(), 変換.大きさ().境界用xyz配列()).ok()?,
        })
    }
}
