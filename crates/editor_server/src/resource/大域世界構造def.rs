//! @explain @coupled 大域世界構造の型契約。`GET|PUT /api/大域世界/構造`が読み書きするJSONの正本であり、
//! 区画割りを持つ(高さ格子は別口のバイナリ資源)。

use serde::{Deserialize, Serialize};

use super::世界の区画割りdef::世界の区画割り;
use super::検証error::資源の確認Error;

/// @proof @purpose 大域世界構造とは、大域世界の区画割りを持つ、`大域世界/構造`のJSON1本ぶんの内容のことである。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(deny_unknown_fields)]
pub struct 大域世界構造 {
    pub 区画割り: 世界の区画割り,
}

impl 大域世界構造 {
    pub fn check(&self) -> Result<(), 資源の確認Error> {
        self.区画割り.check()?;
        Ok(())
    }
}
