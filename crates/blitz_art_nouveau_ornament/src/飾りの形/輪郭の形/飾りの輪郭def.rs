//! 飾りの輪郭。

use blitz_design::{MValueObject, M不変Data};

use crate::幾何::{ずれ, 三次曲線};
use crate::飾りの形::二重線の組み立て::{二重線, 折れ線};

/// 飾りの輪郭とは、部品か群の二重線と、二重線のほかに描く線(仕切りの線・首の線・チェックの線)のことである。座標は部品の左上を原点とする局所の座標か、置いた後の画面の座標である。
#[derive(Debug, Clone, PartialEq)]
pub struct 飾りの輪郭 {
    二重線: 二重線,
    仕切りの線List: Vec<三次曲線>,
    首の線: Option<折れ線>,
    チェックの線: Option<折れ線>,
}

impl M不変Data for 飾りの輪郭 {}
impl MValueObject for 飾りの輪郭 {}

impl 飾りの輪郭 {
    /// 二重線だけの輪郭を作る。
    pub fn from二重線(二重線: 二重線) -> Self {
        Self {
            二重線,
            仕切りの線List: Vec::new(),
            首の線: None,
            チェックの線: None,
        }
    }

    /// 群の項目の境目に引く仕切りの線を持たせた輪郭。
    #[must_use]
    pub fn with仕切りの線List(self, 仕切りの線List: Vec<三次曲線>) -> Self {
        Self { 仕切りの線List, ..self }
    }

    /// 選択の欄の、矢印の部屋の手前に引く首の線を持たせた輪郭。
    #[must_use]
    pub fn with首の線(self, 首の線: 折れ線) -> Self {
        Self { 首の線: Some(首の線), ..self }
    }

    /// チェックの箱の中に引く、チェックの線を持たせた輪郭。
    #[must_use]
    pub fn withチェックの線(self, チェックの線: 折れ線) -> Self {
        Self {
            チェックの線: Some(チェックの線), ..self
        }
    }

    /// 外の線と内の線の二重線。
    pub fn 二重線(&self) -> &二重線 {
        &self.二重線
    }

    /// 仕切りの線。無ければ空である。
    pub fn 仕切りの線List(&self) -> &[三次曲線] {
        &self.仕切りの線List
    }

    /// 首の線。選択の欄だけが持つ。
    pub fn 首の線(&self) -> Option<&折れ線> {
        self.首の線.as_ref()
    }

    /// チェックの線。チェックの箱だけが持つ。
    pub fn チェックの線(&self) -> Option<&折れ線> {
        self.チェックの線.as_ref()
    }

    /// すべての線をずれだけ動かした輪郭。
    #[must_use]
    pub fn with平行移動(&self, ずれ: ずれ) -> Self {
        let 動かした仕切りの線List = self.仕切りの線List.iter().map(|曲線| 三次曲線::new(曲線.始点() + ずれ, 曲線.制御点1() + ずれ, 曲線.制御点2() + ずれ, 曲線.終点() + ずれ)).collect();
        Self {
            二重線: self.二重線.with平行移動(ずれ),
            仕切りの線List: 動かした仕切りの線List,
            首の線: self.首の線.as_ref().map(|線| 線.with平行移動(ずれ)),
            チェックの線: self.チェックの線.as_ref().map(|線| 線.with平行移動(ずれ)),
        }
    }
}
