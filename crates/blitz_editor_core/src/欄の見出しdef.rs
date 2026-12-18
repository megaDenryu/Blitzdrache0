//! @explain 欄の見出し: インスペクターの1つの欄の左に出す、欄が何の値かを言う文字列。層5が決め、層4がそのまま描く。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 欄の見出し(String);

impl M不変Data for 欄の見出し {}
impl MValueObject for 欄の見出し {}

impl 欄の見出し {
    pub fn from表記(表記: impl Into<String>) -> Self {
        Self(表記.into())
    }

    /// @explain 見出しの文字列。層4が部品に描くときに読む。
    pub fn 表記(&self) -> &str {
        &self.0
    }
}
