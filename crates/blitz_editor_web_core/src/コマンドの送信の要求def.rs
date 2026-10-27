//! コマンドの送信の要求。コマンドの素データは道具ごとに形が違うため、Web の契約は JSON の値のまま運び、道具の通信の変換が道具のコマンドへ変換する。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::基準;

/// コマンドの送信の要求とは、基準と、1つの履歴の項目として適用するコマンドの素データの列の組のことである。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct コマンドの送信の要求 {
    基準: 基準,
    #[cfg_attr(feature = "typescript", ts(type = "Array<unknown>"))]
    コマンドの列: Vec<serde_json::Value>,
}

impl M不変Data for コマンドの送信の要求 {}
impl MValueObject for コマンドの送信の要求 {}

impl コマンドの送信の要求 {
    /// 基準と、コマンドの素データの列から作る。
    pub fn new(基準: 基準, コマンドの列: Vec<serde_json::Value>) -> Self {
        Self { 基準, コマンドの列 }
    }

    pub(crate) fn into基準とコマンドの列(self) -> (基準, Vec<serde_json::Value>) {
        (self.基準, self.コマンドの列)
    }
}
