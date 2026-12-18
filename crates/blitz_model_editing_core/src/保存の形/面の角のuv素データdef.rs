//! @purpose @explain 面の角の UV の保存の形。未設定を null で、置いた UV の位置を u と v の2つの数値の組で書く。
//! 面の角は頂点の数倍あり、UV の層ごとに全部を書くので、選択肢の名前を1つずつ書かない短い形にする。

use serde::{Deserialize, Serialize};

use super::{UVの層の値の確認Error, モデルの値の確認Error};
use crate::{UVの位置, 面の角のUV};

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub(super) struct 面の角のUV素データ {
    置いた位置: Option<[f32; 2]>, // None が未設定
}

impl 面の角のUV素データ {
    pub(super) fn from面の角のuv(uv: &面の角のUV) -> Self {
        match uv {
            面の角のUV::未設定 => Self { 置いた位置: None },
            面の角のUV::置いた(位置) => Self {
                置いた位置: Some([位置.u(), 位置.v()])
            },
        }
    }

    // @contract @explain 2つの成分が有限かを確認して、面の角の UV を作る。値は変えない。
    pub(super) fn try_to面の角のuv(&self) -> Result<面の角のUV, モデルの値の確認Error> {
        match self.置いた位置 {
            None => Ok(面の角のUV::未設定),
            Some([u, v]) => Ok(面の角のUV::置いた(UVの位置::try_from成分(u, v).map_err(UVの層の値の確認Error::from)?)),
        }
    }
}
