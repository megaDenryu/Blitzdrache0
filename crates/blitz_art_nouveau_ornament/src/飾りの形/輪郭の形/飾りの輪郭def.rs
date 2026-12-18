//! 飾りの輪郭。

use blitz_design::{MValueObject, M不変Data};

use super::添える線def::添える線;
use crate::幾何::{ずれ, 三次曲線};
use crate::飾りの形::二重線の組み立て::{二重線, 折れ線};

/// @explain 飾りの輪郭とは、部品か群の二重線と、二重線のほかに描く線(添える線)のことである。座標は部品の左上を原点とする局所の座標か、置いた後の画面の座標である。
#[derive(Debug, Clone, PartialEq)]
pub struct 飾りの輪郭 {
    二重線: 二重線,
    添える線: 添える線,
}

impl M不変Data for 飾りの輪郭 {}
impl MValueObject for 飾りの輪郭 {}

impl 飾りの輪郭 {
    pub fn from二重線(二重線: 二重線) -> Self {
        Self { 二重線, 添える線: 添える線::なし }
    }

    #[must_use]
    pub fn with仕切りの線list(self, 仕切りの線list: Vec<三次曲線>) -> Self {
        Self {
            添える線: 添える線::仕切りの線list(仕切りの線list),
            ..self
        }
    }

    /// @explain 選択の欄の、矢印の部屋の手前に引く首の線を添えた輪郭。
    #[must_use]
    pub fn with首の線(self, 首の線: 折れ線) -> Self {
        Self {
            添える線: 添える線::首の線(首の線), ..self
        }
    }

    /// @explain チェックの箱の中に引く、チェックの線を添えた輪郭。
    #[must_use]
    pub fn withチェックの線(self, チェックの線: 折れ線) -> Self {
        Self {
            添える線: 添える線::チェックの線(チェックの線),
            ..self
        }
    }

    pub fn 二重線(&self) -> &二重線 {
        &self.二重線
    }

    pub fn 添える線(&self) -> &添える線 {
        &self.添える線
    }

    #[must_use]
    pub fn with平行移動(&self, ずれ: ずれ) -> Self {
        let 動かした添える線 = match &self.添える線 {
            添える線::なし => 添える線::なし,
            添える線::仕切りの線list(仕切りの線list) => 添える線::仕切りの線list(
                仕切りの線list
                    .iter()
                    .map(|曲線| 三次曲線::from始点と制御点と終点(曲線.始点() + ずれ, 曲線.制御点1() + ずれ, 曲線.制御点2() + ずれ, 曲線.終点() + ずれ))
                    .collect(),
            ),
            添える線::首の線(線) => 添える線::首の線(線.with平行移動(ずれ)),
            添える線::チェックの線(線) => 添える線::チェックの線(線.with平行移動(ずれ)),
        };
        Self {
            二重線: self.二重線.with平行移動(ずれ),
            添える線: 動かした添える線,
        }
    }
}
