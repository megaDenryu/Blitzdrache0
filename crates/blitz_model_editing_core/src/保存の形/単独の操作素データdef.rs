//! 単独の操作の保存の形。第1段は鏡に映すだけである。

use blitz_math::メートル;
use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 座標軸素データ};
use crate::{単独の操作, 鏡に映す設定};

#[derive(Serialize, Deserialize)]
pub(super) enum 単独の操作素データ {
    /// 保存したファイルの鍵の名前なので、`単独の操作::鏡に映す` と表記が違っても変えない。
    鏡に写す { 軸: 座標軸素データ, 面の位置: f32 },
}

impl 単独の操作素データ {
    pub(super) fn from単独の操作(操作: &単独の操作) -> Self {
        match 操作 {
            単独の操作::鏡に映す(設定) => Self::鏡に写す {
                軸: 座標軸素データ::from座標軸(設定.軸()),
                面の位置: 設定.面の位置().値(),
            },
        }
    }

    // 面の位置が有限か、鏡に映す設定の範囲の中かを検めて、単独の操作を作る。
    pub(super) fn try_into単独の操作(self) -> Result<単独の操作, モデルの値の確認Error> {
        match self {
            Self::鏡に写す { 軸, 面の位置 } => Ok(単独の操作::鏡に映す(鏡に映す設定::try_from軸と面の位置(軸.to座標軸(), メートル::try_new(面の位置)?)?)),
        }
    }
}
