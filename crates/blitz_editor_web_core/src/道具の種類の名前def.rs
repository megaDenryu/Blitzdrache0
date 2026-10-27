//! 道具の通信の変換が名乗る道具の種類の名前。ブラウザは開く・新しく作るの要求でこの名前を送り、ゲートウェイと要求の受け手は名前で道具の通信の変換を引く。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// 道具の種類の名前とは、道具の通信の変換が名乗り、ブラウザが道具を名指すときに送る名前のことである。登録簿の中で同じ名前の道具は1つだけである。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(transparent)]
pub struct 道具の種類の名前(String);

impl M不変Data for 道具の種類の名前 {}
impl MValueObject for 道具の種類の名前 {}

impl 道具の種類の名前 {
    /// 名前の文字列を道具の種類の名前として包む。道具の通信の変換は自分の名前の定数から作り、通信の側は JSON から読む。
    pub fn new(名前: &str) -> Self {
        Self(名前.to_string())
    }
}

impl fmt::Display for 道具の種類の名前 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(&self.0)
    }
}
