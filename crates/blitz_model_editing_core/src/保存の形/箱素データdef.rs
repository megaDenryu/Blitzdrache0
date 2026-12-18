//! @explain 箱の寸法の保存の形。長さはメートルの数値、分割数は整数で持つ。

use blitz_math::メートル;
use serde::{Deserialize, Serialize};

use super::モデルの値の確認Error;
use crate::{箱の分割数, 箱の寸法, 箱の寸法Parameter};

#[derive(Serialize, Deserialize)]
pub(super) struct 箱素データ {
    幅: f32,
    奥行き: f32,
    高さ: f32,
    幅の分割数: u32,
    奥行きの分割数: u32,
    高さの分割数: u32,
}

impl 箱素データ {
    pub(super) fn from箱の寸法(寸法: &箱の寸法) -> Self {
        Self {
            幅: 寸法.幅().値(),
            奥行き: 寸法.奥行き().値(),
            高さ: 寸法.高さ().値(),
            幅の分割数: u32::from(寸法.幅の分割数().数()),
            奥行きの分割数: u32::from(寸法.奥行きの分割数().数()),
            高さの分割数: u32::from(寸法.高さの分割数().数()),
        }
    }

    // @contract @explain 長さが有限か、分割数が箱の分割数の範囲内か、長さが箱の寸法の範囲内かを確認して、箱の寸法を作る。
    pub(super) fn try_into箱の寸法(self) -> Result<箱の寸法, モデルの値の確認Error> {
        let 材料 = 箱の寸法Parameter::default()
            .with幅(メートル::try_new(self.幅)?)
            .with奥行き(メートル::try_new(self.奥行き)?)
            .with高さ(メートル::try_new(self.高さ)?)
            .with幅の分割数(箱の分割数::try_from数(self.幅の分割数)?)
            .with奥行きの分割数(箱の分割数::try_from数(self.奥行きの分割数)?)
            .with高さの分割数(箱の分割数::try_from数(self.高さの分割数)?);
        Ok(箱の寸法::try_from材料(材料)?)
    }
}
