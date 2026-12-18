//! @explain 押し出しの控えの保存の形。押し出しの設定と、押し出しを縛る鏡の面(鏡像の層の識別子と鏡像の設定)の列を持つ。

use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 押し出しの設定素データ, 鏡像の設定素データ};
use crate::押し出し::{押し出しを縛る鏡の面, 押し出しを縛る鏡の面List};
use crate::{層の識別子, 押し出しの控え};

#[derive(Serialize, Deserialize)]
pub(super) struct 押し出しの控え素データ {
    設定: 押し出しの設定素データ,
    縛る鏡の面: Vec<押し出しを縛る鏡の面素データ>, // 積み重ねの下から順
}

#[derive(Serialize, Deserialize)]
struct 押し出しを縛る鏡の面素データ {
    鏡像の層: u32,
    設定: 鏡像の設定素データ,
}

impl 押し出しの控え素データ {
    pub(super) fn from押し出しの控え(控え: &押し出しの控え) -> Self {
        Self {
            設定: 押し出しの設定素データ::from押し出しの設定(控え.設定()),
            縛る鏡の面: 控え
                .縛る鏡の面list()
                .鏡の面list()
                .iter()
                .map(|鏡の面| 押し出しを縛る鏡の面素データ {
                    鏡像の層: 鏡の面.鏡像の層().番号(),
                    設定: 鏡像の設定素データ::from鏡像の設定(鏡の面.設定()),
                })
                .collect(),
        }
    }

    // @explain 押し出しの設定と、鏡の面ごとの鏡像の設定を確認して、押し出しの控えを作る。
    pub(super) fn try_to押し出しの控え(&self) -> Result<押し出しの控え, モデルの値の確認Error> {
        let 鏡の面list = self
            .縛る鏡の面
            .iter()
            .map(|鏡の面| Ok(押し出しを縛る鏡の面::from鏡像の層と設定(層の識別子::from番号(鏡の面.鏡像の層), 鏡の面.設定.try_to鏡像の設定()?)))
            .collect::<Result<Vec<_>, モデルの値の確認Error>>()?;
        Ok(押し出しの控え::from設定と縛る鏡の面list(
            self.設定.try_to押し出しの設定()?,
            押し出しを縛る鏡の面List::from下から順の鏡の面list(鏡の面list),
        ))
    }
}
