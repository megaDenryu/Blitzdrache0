//! 配置情報の種類の表示名: 一覧の見出しとインスペクターの種類の欄に出す、配置情報の種類の名前(「建物」「動物」)。種類ごとの `配置情報格納先` が定数で持つ。

use blitz_design::{MValueObject, M不変Data};

/// 配置情報の種類の表示名とは、配置情報の種類を利用者へ言う名前のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 配置情報の種類の表示名(&'static str);

impl M不変Data for 配置情報の種類の表示名 {}
impl MValueObject for 配置情報の種類の表示名 {}

impl 配置情報の種類の表示名 {
    /// 表示名の文字列から作る。種類ごとの `配置情報格納先` の定数で使う。
    pub const fn new(表記: &'static str) -> Self {
        Self(表記)
    }

    /// 表示名の文字列。
    pub fn 表記(&self) -> &'static str {
        self.0
    }
}
