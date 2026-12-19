use std::fmt;

use blitz_asset_compiler::チャンク座標;
use blitz_design::M不変Data;

use crate::ベイクの知らせ;

/// @proof チャンクの中身の知らせとは、中身を組めたチャンクの座標と、その中身のベイクの知らせの組のことである。知らせはベイクを断らず、そのチャンクの中身は書き出す。
#[derive(Debug, Clone)]
pub struct チャンクの中身の知らせ {
    座標: チャンク座標,
    中身: ベイクの知らせ,
}

impl M不変Data for チャンクの中身の知らせ {}

impl チャンクの中身の知らせ {
    pub(crate) fn from座標と中身(座標: チャンク座標, 中身: ベイクの知らせ) -> Self {
        Self { 座標, 中身 }
    }

    pub fn 座標(&self) -> チャンク座標 {
        self.座標
    }
}

impl fmt::Display for チャンクの中身の知らせ {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "チャンク({}, {})の中身: {}", self.座標.x(), self.座標.z(), self.中身)
    }
}
