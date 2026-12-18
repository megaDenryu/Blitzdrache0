//! @explain @coupled 鏡像の設定の保存の形。鏡像の層の単独の操作と、押し出しの控えが持つ鏡の面が、同じ形で書く。

use blitz_math::メートル;
use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 座標軸素データ, 残す側素データ};
use crate::{鏡像の設定, 鏡像の設定Parameter};

#[derive(Serialize, Deserialize)]
pub(super) struct 鏡像の設定素データ {
    軸: 座標軸素データ,
    面の位置: f32,
    継ぎ目をつなぐ: bool,
    許容の幅: f32,
    鏡の面を超えない: bool,
    残す側: 残す側素データ,
}

impl 鏡像の設定素データ {
    pub(super) fn from鏡像の設定(設定: &鏡像の設定) -> Self {
        Self {
            軸: 座標軸素データ::from座標軸(設定.軸()),
            面の位置: 設定.面の位置().値(),
            継ぎ目をつなぐ: 設定.継ぎ目をつなぐか(),
            許容の幅: 設定.許容の幅().値(),
            鏡の面を超えない: 設定.鏡の面を超えないか(),
            残す側: 残す側素データ::from残す側(設定.残す側()),
        }
    }

    // @contract @explain 面の位置と許容の幅が有限か、鏡像の設定の範囲内かを確認して、鏡像の設定を作る。
    pub(super) fn try_to鏡像の設定(&self) -> Result<鏡像の設定, モデルの値の確認Error> {
        let 材料 = 鏡像の設定Parameter::default()
            .with軸(self.軸.to座標軸())
            .with面の位置(メートル::try_new(self.面の位置)?)
            .with継ぎ目をつなぐか(self.継ぎ目をつなぐ)
            .with許容の幅(メートル::try_new(self.許容の幅)?)
            .with鏡の面を超えないか(self.鏡の面を超えない)
            .with残す側(self.残す側.to残す側());
        Ok(鏡像の設定::try_from材料(材料)?)
    }
}
