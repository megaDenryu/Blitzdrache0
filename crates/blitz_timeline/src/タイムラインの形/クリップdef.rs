//! @explain トラックの上のクリップ。始まりと終わりを持つ区間であり、何を動かすかは種類の名前が指すクリップの種類が決める。

use blitz_design::{MValueObject, M不変Data};

use crate::{クリップの区間, 種類のデータ, 種類の名前};

/// @explain クリップとは、トラックの上で始まりと終わりを持つ区間と、種類の名前と、種類のデータの組のことである。何を動かすかを知らない。
/// 種類の名前が無いクリップは、登録簿で種類を探せないので何も呼ばれない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct クリップ {
    区間: クリップの区間,
    種類: Option<種類の名前>,
    データ: 種類のデータ,
}

impl M不変Data for クリップ {}
impl MValueObject for クリップ {}

impl クリップ {
    pub fn from区間と種類とデータ(区間: クリップの区間, 種類: Option<種類の名前>, データ: 種類のデータ) -> Self {
        Self { 区間, 種類, データ }
    }

    pub fn 区間(&self) -> &クリップの区間 {
        &self.区間
    }

    /// @explain クリップの種類を名指す名前。無ければ、クリップの種類を探せない。
    pub fn 種類(&self) -> Option<&種類の名前> {
        self.種類.as_ref()
    }

    /// @explain クリップの種類だけが読むデータ。
    pub fn データ(&self) -> &種類のデータ {
        &self.データ
    }
}
