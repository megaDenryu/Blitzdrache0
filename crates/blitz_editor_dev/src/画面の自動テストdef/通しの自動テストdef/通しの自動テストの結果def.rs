//! 通しの自動テストの結果: 計画の回数を描き終えたときに通しの自動テストが答える合否と、最初に見つけた食い違いの説明。

use blitz_design::{MValueObject, M不変Data, M観測結果};

/// 通しの自動テストの食い違いとは、通しの自動テストの操作の前か後のファイルの中身の状態が期待と違ったことを、人へ見せる文で説明したもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 通しの自動テストの食い違い {
    説明: String,
}

impl M不変Data for 通しの自動テストの食い違い {}
impl MValueObject for 通しの自動テストの食い違い {}

impl 通しの自動テストの食い違い {
    /// 説明の文から作る。
    pub(crate) fn new(説明: impl Into<String>) -> Self {
        Self { 説明: 説明.into() }
    }

    /// 人へ見せる説明の文。
    pub(crate) fn 説明(&self) -> &str {
        &self.説明
    }
}

/// 通しの自動テストの結果とは、手順の表の操作がすべて期待どおりだったか、最初に見つけた食い違いか、計画の回数を描き終えても手順が残っていたかのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 通しの自動テストの観測結果 {
    通った,
    食い違った(通しの自動テストの食い違い),
    終わらなかった,
}

impl M不変Data for 通しの自動テストの観測結果 {}
impl M観測結果 for 通しの自動テストの観測結果 {}
