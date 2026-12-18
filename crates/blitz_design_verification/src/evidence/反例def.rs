//! @explain 反例とは、反証済みの根拠のことである。どの検証の方式で見つけたかと、何が期待と違ったかの説明と、人がその状況へ戻るための再現の材料を持つ。

use super::検証の方式;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 反例 {
    方式: 検証の方式,
    説明: String,
    再現の材料: Vec<(String, String)>, // 前状態・入力・状態遷移・得られた出来事・期待した出来事のような、名前と値の対
}

impl 反例 {
    pub fn new(方式: 検証の方式, 説明: String, 再現の材料: Vec<(String, String)>) -> Self {
        Self { 方式, 説明, 再現の材料 }
    }

    pub fn 方式(&self) -> 検証の方式 {
        self.方式
    }

    pub fn 説明(&self) -> &str {
        &self.説明
    }

    /// @explain 名前と値の対の一覧。人がその状況へ戻るために持つ。
    pub fn 再現の材料(&self) -> &[(String, String)] {
        &self.再現の材料
    }
}
