//! @explain 有限の実数の生成Error: コンポーネントの欄の長さかコンポーネントの欄の角度にする数が、非数(NaN)か無限大であること。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

/// @explain 有限の実数の生成Errorとは、コンポーネントの欄の長さかコンポーネントの欄の角度にする数が、非数(NaN)か無限大であることである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 有限の実数の生成Error {
    有限でない実数: f64,
}

impl M不変Data for 有限の実数の生成Error {}
impl MValueObject for 有限の実数の生成Error {}

impl 有限の実数の生成Error {
    // @explain エラーの原因となった値から作る。
    pub(crate) fn from有限でない実数(有限でない実数: f64) -> Self {
        Self { 有限でない実数 }
    }

    /// @explain エラーの原因となった有限でない実数。
    pub fn 有限でない実数(&self) -> f64 {
        self.有限でない実数
    }
}

impl fmt::Display for 有限の実数の生成Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "欄の数値 {} が有限でない", self.有限でない実数)
    }
}

impl std::error::Error for 有限の実数の生成Error {}
