//! 造成のコマンドを今のチャンクの高さのファイルで確かめ終えた結果。確かめるメソッドだけが作る。

use blitz_design::{M不変データ, M値オブジェクト};

use crate::造成のコマンド;

/// 確かめた造成とは、造成のコマンドを今のチャンクの高さのファイルで確かめ終えた結果のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 確かめた造成(造成のコマンド);

impl M不変データ for 確かめた造成 {}
impl M値オブジェクト for 確かめた造成 {}

impl 確かめた造成 {
    pub(crate) fn 確かめ終えたコマンドから作る(コマンド: 造成のコマンド) -> Self {
        Self(コマンド)
    }

    pub(crate) fn コマンド(&self) -> &造成のコマンド {
        &self.0
    }
}
