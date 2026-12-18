//! @explain @coupled 大域世界構造の型契約。`GET|PUT /api/大域世界/構造`が読み書きするJSONの正本であり、
//! 区画割りと広域道路一覧を1つの直列化単位へ束ねる(高さ格子は別口のバイナリ資源)。

use serde::{Deserialize, Serialize};

use super::世界の区画割りdef::世界の区画割り;
use super::広域道路def::広域道路;
use super::検証error::資源の確認Error;

/// @proof @purpose 大域世界構造とは、大域世界の区画割りと広域道路一覧をまとめた、`大域世界/構造`の
/// JSON1本ぶんの内容のことである。幹線は分岐するため、広域道路は
/// 何本でも置ける一覧で持つ(1本も無い状態は空の列で表す)。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 大域世界構造 {
    pub 区画割り: 世界の区画割り,
    pub 広域道路一覧: Vec<広域道路>,
}

impl 大域世界構造 {
    pub fn check(&self) -> Result<(), 資源の確認Error> {
        self.区画割り.check()?;
        for 道路 in &self.広域道路一覧 {
            道路.check()?;
        }
        Ok(())
    }
}
