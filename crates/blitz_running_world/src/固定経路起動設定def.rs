//! @explain km級の固定経路を表す起動設定。水平面の始点と終点、および1フレームの移動量を持つ。

use blitz_engine::固定経路;
use blitz_math::{大域メートル, 大域ワールド位置};

/// @explain km級の固定経路を表す起動設定。水平面の始点と終点、および1フレームの移動量を持つ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 固定経路起動設定 {
    /// @explain 始点の東方向の位置(メートル)。
    pub 始点東メートル: f64,
    /// @explain 始点の南方向の位置(メートル)。
    pub 始点南メートル: f64,
    /// @explain 終点の東方向の位置(メートル)。
    pub 終点東メートル: f64,
    /// @explain 終点の南方向の位置(メートル)。
    pub 終点南メートル: f64,
    /// @explain 1フレームで進む距離(メートル)。
    pub 一フレーム移動量メートル: f64,
}

impl Default for 固定経路起動設定 {
    fn default() -> Self {
        Self {
            始点東メートル: -150.0,
            始点南メートル: 0.0,
            終点東メートル: 250.0,
            終点南メートル: 0.0,
            一フレーム移動量メートル: 5.0,
        }
    }
}

impl 固定経路起動設定 {
    /// @contract @explain 固定経路へ写す。端点か移動量が不正ならエラーを返す。
    pub fn try_into固定経路(self) -> Result<固定経路, blitz_engine::固定経路の生成Error> {
        固定経路::try_new(
            try_経路端点を組み立てる(self.始点東メートル, self.始点南メートル)?,
            try_経路端点を組み立てる(self.終点東メートル, self.終点南メートル)?,
            大域メートル::try_new(self.一フレーム移動量メートル).map_err(|_| blitz_engine::固定経路の生成Error::移動量不正)?,
        )
    }
}

fn try_経路端点を組み立てる(東メートル: f64, 南メートル: f64) -> Result<大域ワールド位置, blitz_engine::固定経路の生成Error> {
    let 東 = 大域メートル::try_new(東メートル).map_err(|_| blitz_engine::固定経路の生成Error::端点非有限)?;
    let 南 = 大域メートル::try_new(南メートル).map_err(|_| blitz_engine::固定経路の生成Error::端点非有限)?;
    Ok(大域ワールド位置::new(東, 大域メートル::new(0.0), 南))
}
