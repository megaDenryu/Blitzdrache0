//! @explain 円柱の寸法の保存の形。半径と高さは長さのメートルの数値、分割数は整数で持つ。

use blitz_math::メートル;
use serde::{Deserialize, Serialize};

use super::モデルの値の確認Error;
use crate::{元の形の分割数, 元の形の長さ, 円柱の寸法, 周の分割数};

#[derive(Serialize, Deserialize)]
pub(super) struct 円柱素データ {
    半径: f32,
    高さ: f32,
    周の分割数: u32,
    高さの分割数: u32,
}

impl 円柱素データ {
    pub(super) fn from円柱の寸法(寸法: &円柱の寸法) -> Self {
        let (半径, 高さ, 周の分割数, 高さの分割数) = 寸法.全項目();
        Self {
            半径: 半径.メートル().値(),
            高さ: 高さ.メートル().値(),
            周の分割数: u32::from(周の分割数.数()),
            高さの分割数: u32::from(高さの分割数.数()),
        }
    }

    // @explain 長さが有限で0より大きく10000以下か、分割数が範囲内かを確認して、円柱の寸法を作る。
    pub(super) fn try_into円柱の寸法(self) -> Result<円柱の寸法, モデルの値の確認Error> {
        Ok(円柱の寸法::from全項目(
            元の形の長さ::try_fromメートル(メートル::try_new(self.半径)?)?,
            元の形の長さ::try_fromメートル(メートル::try_new(self.高さ)?)?,
            周の分割数::try_from数(self.周の分割数)?,
            元の形の分割数::try_from数(self.高さの分割数)?,
        ))
    }
}
