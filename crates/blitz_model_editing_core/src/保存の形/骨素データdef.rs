//! @explain @contract @coupled 骨の保存の形。識別子・親の識別子・根と先と横の向きを持つ。根と先は位置を、横の向きは単位方向を、3つの成分で書く。骨格のファイルの保存の形が、骨の列の1本ずつに使う。

use blitz_design::MEntity;
use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, モデルの骨格の値の確認Error, 三成分素データ};
use crate::{骨, 骨の識別子, 骨の配置};

#[derive(Serialize, Deserialize)]
pub(crate) struct 骨素データ {
    識別子: u32,
    親: Option<u32>,
    根: 三成分素データ,
    先: 三成分素データ,
    横の向き: 三成分素データ,
}

impl 骨素データ {
    pub(crate) fn from骨(骨: &骨) -> Self {
        let 配置 = 骨.配置();
        Self {
            識別子: 骨.識別子().番号(),
            親: 骨.親().map(|親| 親.番号()),
            根: 三成分素データ::from位置(配置.根()),
            先: 三成分素データ::from位置(配置.先()),
            横の向き: 三成分素データ::from方向(配置.横の向き()),
        }
    }

    // @contract @explain @coupled 根・先・横の向きの各成分が有限か・横の向きが単位方向か・骨の配置の不変条件を満たすかを、値を変えずに確認して、骨を作る。親が骨格にあることは、骨格を作るときに確認する。
    pub(crate) fn try_to骨(&self) -> Result<骨, モデルの値の確認Error> {
        let 配置 = 骨の配置::try_from根と先と横の向き(self.根.try_to位置()?, self.先.try_to位置()?, self.横の向き.try_to方向()?).map_err(モデルの骨格の値の確認Error::from)?;
        Ok(骨::from識別子と親と配置(骨の識別子::from番号(self.識別子), self.親.map(骨の識別子::from番号), 配置))
    }
}
