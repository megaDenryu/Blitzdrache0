//! 三成分素データ: ローカルの位置か変位か方向を、x・y・z の3つの数値で書く保存の形。

use blitz_math::{ローカル, 位置, 変位, 方向};
use serde::{Deserialize, Serialize};

use super::モデルの値の確認Error;

#[derive(Serialize, Deserialize)]
pub(super) struct 三成分素データ {
    x: f32,
    y: f32,
    z: f32,
}

impl 三成分素データ {
    pub(super) fn from位置(座標: 位置<ローカル>) -> Self {
        Self {
            x: 座標.x().値(),
            y: 座標.y().値(),
            z: 座標.z().値(),
        }
    }

    pub(super) fn from変位(変位: 変位<ローカル>) -> Self {
        Self {
            x: 変位.x().値(),
            y: 変位.y().値(),
            z: 変位.z().値(),
        }
    }

    pub(super) fn from方向(向き: 方向<ローカル>) -> Self {
        Self {
            x: 向き.x(),
            y: 向き.y(),
            z: 向き.z(),
        }
    }

    // 3つの成分が有限かを確認して、位置を作る。
    pub(super) fn try_to位置(&self) -> Result<位置<ローカル>, モデルの値の確認Error> {
        Ok(位置::try_from_xyz配列([self.x, self.y, self.z])?)
    }

    // 3つの成分が有限かを確認して、変位を作る。変位は、原点からその座標までの変位として作る。
    pub(super) fn try_to変位(&self) -> Result<変位<ローカル>, モデルの値の確認Error> {
        Ok(位置::<ローカル>::try_from_xyz配列([self.x, self.y, self.z])?.原点からの変位())
    }

    // 3つの成分が有限で、長さが1から許容差の内にあるかを確認して、値を変えずに方向を作る。
    pub(super) fn try_to方向(&self) -> Result<方向<ローカル>, モデルの値の確認Error> {
        Ok(方向::try_from_xyz配列([self.x, self.y, self.z])?)
    }
}
