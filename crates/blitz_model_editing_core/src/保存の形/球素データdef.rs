//! 球の寸法の保存の形。半径は長さのメートルの数値、分割数は整数で持つ。

use blitz_math::メートル;
use serde::{Deserialize, Serialize};

use super::モデルの値の確認Error;
use crate::{元の形の分割数, 元の形の長さ, 球の寸法};

#[derive(Serialize, Deserialize)]
pub(super) struct 球素データ {
    半径: f32,
    経度の分割数: u32,
    緯度の分割数: u32,
}

impl 球素データ {
    pub(super) fn from球の寸法(寸法: &球の寸法) -> Self {
        Self {
            半径: 寸法.半径().メートル().値(),
            経度の分割数: u32::from(寸法.経度の分割数().数()),
            緯度の分割数: u32::from(寸法.緯度の分割数().数()),
        }
    }

    // 長さが有限で0より大きく10000以下か、分割数が範囲内かを確認して、球の寸法を作る。
    pub(super) fn try_into球の寸法(self) -> Result<球の寸法, モデルの値の確認Error> {
        Ok(球の寸法::default()
            .with半径(元の形の長さ::try_fromメートル(メートル::try_new(self.半径)?)?)
            .with経度の分割数(元の形の分割数::try_from数(self.経度の分割数)?)
            .with緯度の分割数(元の形の分割数::try_from数(self.緯度の分割数)?))
    }
}
