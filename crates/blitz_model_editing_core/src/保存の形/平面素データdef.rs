//! 平面の寸法の保存の形。幅と奥行きは長さのメートルの数値、分割数は整数で持つ。

use blitz_math::メートル;
use serde::{Deserialize, Serialize};

use super::モデルの値の確認Error;
use crate::{元の形の分割数, 元の形の長さ, 平面の寸法};

#[derive(Serialize, Deserialize)]
pub(super) struct 平面素データ {
    幅: f32,
    奥行き: f32,
    幅の分割数: u32,
    奥行きの分割数: u32,
}

impl 平面素データ {
    pub(super) fn from平面の寸法(寸法: &平面の寸法) -> Self {
        Self {
            幅: 寸法.幅().メートル().値(),
            奥行き: 寸法.奥行き().メートル().値(),
            幅の分割数: u32::from(寸法.幅の分割数().数()),
            奥行きの分割数: u32::from(寸法.奥行きの分割数().数()),
        }
    }

    // 長さが有限で0より大きく10000以下か、分割数が範囲内かを確認して、平面の寸法を作る。
    pub(super) fn try_into平面の寸法(self) -> Result<平面の寸法, モデルの値の確認Error> {
        Ok(平面の寸法::default()
            .with幅(元の形の長さ::try_fromメートル(メートル::try_new(self.幅)?)?)
            .with奥行き(元の形の長さ::try_fromメートル(メートル::try_new(self.奥行き)?)?)
            .with幅の分割数(元の形の分割数::try_from数(self.幅の分割数)?)
            .with奥行きの分割数(元の形の分割数::try_from数(self.奥行きの分割数)?))
    }
}
