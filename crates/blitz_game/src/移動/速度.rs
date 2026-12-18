//! @explain @purpose 胴体の速度: 水平の速度と鉛直の速度の対。空中の移動状態が持ち、掃引と滑りの反復が接触の面に沿わせる。
//!
//! 鉛直を水平と別の成分で持つのは、重力が鉛直だけを進め、落下の上限が鉛直だけに掛かるためである。
//! 面に沿わせる演算は3成分を一度に扱うため、1秒ぶんの変位へ変換してから変位の代数を使う。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{メートル, メートル毎秒, メートル毎秒毎秒, ワールド, 変位, 方向, 秒};

use super::東と南の速度::水平の速度;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 胴体の速度 {
    水平: 水平の速度,
    鉛直: メートル毎秒, // 正が上向き
}

impl M不変Data for 胴体の速度 {}
impl MValueObject for 胴体の速度 {}

impl 胴体の速度 {
    pub fn 静止() -> Self {
        Self::new(水平の速度::zero(), メートル毎秒::new(0.0))
    }

    pub fn new(水平: 水平の速度, 鉛直: メートル毎秒) -> Self {
        Self { 水平, 鉛直 }
    }

    pub fn 水平だけ(水平: 水平の速度) -> Self {
        Self::new(水平, メートル毎秒::new(0.0))
    }

    pub fn 水平(&self) -> 水平の速度 {
        self.水平
    }

    pub fn 鉛直(&self) -> メートル毎秒 {
        self.鉛直
    }

    pub fn calc刻みぶんの変位(&self, 刻み: 秒) -> 変位<ワールド> {
        self.水平.calc刻みぶんの変位(刻み) + 変位::from成分(メートル::new(0.0), self.鉛直 * 刻み, メートル::new(0.0))
    }

    // @explain 重力で鉛直の速度を1刻みぶん落とし、落下の速さの上限で切り詰めた速度。
    pub(crate) fn step重力で落下(self, 重力の加速度: メートル毎秒毎秒, 刻み: 秒, 落下の速さの上限: メートル毎秒) -> Self {
        let 落とした = self.鉛直 - 重力の加速度 * 刻み;
        let 上限 = メートル毎秒::new(-落下の速さの上限.値());
        Self::new(self.水平, if 落とした < 上限 { 上限 } else { 落とした })
    }

    // @explain 接触の面へ向かう成分を除いた速度。面から離れる向きの速度はそのまま残す。
    pub(crate) fn calc接触面に沿った速度(self, 法線: 方向<ワールド>) -> Self {
        let 一秒ぶん = self.一秒ぶんの変位();
        if 一秒ぶん.方向に沿う長さ(法線) >= メートル::new(0.0) {
            return self;
        }
        Self::from一秒ぶんの変位(一秒ぶん.方向の成分を除く(法線))
    }

    fn 一秒ぶんの変位(&self) -> 変位<ワールド> {
        self.calc刻みぶんの変位(秒::new(1.0))
    }

    fn from一秒ぶんの変位(変位: 変位<ワールド>) -> Self {
        Self::new(水平の速度::from成分(メートル毎秒::new(変位.x().値()), メートル毎秒::new(変位.z().値())), メートル毎秒::new(変位.y().値()))
    }
}
