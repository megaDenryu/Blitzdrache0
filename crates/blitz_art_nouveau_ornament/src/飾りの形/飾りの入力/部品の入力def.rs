//! 部品の入力。

use blitz_design::{MValueObject, M不変Data};

use super::{部品Kind, 部品の状態};
use crate::幾何::{ずれ, 矩形};
use crate::飾りの形::輪郭の形::ダイアログの形::calcダイアログの二重線;
use crate::飾りの形::輪郭の形::チェックの箱の形::calcチェックの箱の二重線;
use crate::飾りの形::輪郭の形::ボタンの形::{calc丸いボタンの二重線, calc主ボタンの二重線};
use crate::飾りの形::輪郭の形::入力欄の形::calc入力欄の二重線;
use crate::飾りの形::輪郭の形::折りたたみの見出しの形::calc折りたたみの見出しの二重線;
use crate::飾りの形::輪郭の形::選択の欄の形::calc選択の欄の二重線;
use crate::飾りの形::輪郭の形::飾りの輪郭;

/// 部品の入力とは、1つの部品の二重線の輪郭を作るための値(輪郭の形の種類・矩形・状態)のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 部品の入力 {
    種類: 部品Kind,
    矩形: 矩形,
    状態: 部品の状態,
}

impl M不変Data for 部品の入力 {}
impl MValueObject for 部品の入力 {}

impl 部品の入力 {
    /// 種類・矩形・状態から作る。
    pub const fn from種類と矩形と状態(種類: 部品Kind, 矩形: 矩形, 状態: 部品の状態) -> Self {
        Self { 種類, 矩形, 状態 }
    }

    /// 輪郭の形の種類。
    pub const fn 種類(&self) -> 部品Kind {
        self.種類
    }

    /// 部品の矩形。
    pub const fn 矩形(&self) -> 矩形 {
        self.矩形
    }

    /// 部品の状態。
    pub const fn 状態(&self) -> 部品の状態 {
        self.状態
    }

    /// 部品の二重線と、二重線のほかに描く線。画面の座標である。
    pub fn to飾りの輪郭(&self) -> 飾りの輪郭 {
        let 大きさ = self.矩形.幅と高さ();
        let 局所の輪郭 = match self.種類 {
            部品Kind::主ボタン => calc主ボタンの二重線(大きさ),
            部品Kind::丸いボタン => calc丸いボタンの二重線(大きさ),
            部品Kind::入力欄 => calc入力欄の二重線(大きさ),
            部品Kind::選択の欄 => calc選択の欄の二重線(大きさ),
            部品Kind::チェックの箱 => calcチェックの箱の二重線(大きさ),
            部品Kind::折りたたみの見出し => calc折りたたみの見出しの二重線(大きさ),
            部品Kind::ダイアログ => calcダイアログの二重線(大きさ),
        };
        局所の輪郭.with平行移動(ずれ::from成分(self.矩形.左(), self.矩形.上()))
    }
}
