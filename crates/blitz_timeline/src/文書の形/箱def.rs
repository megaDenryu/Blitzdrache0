//! トラックの上の箱。始まりと終わりを持つ区間であり、何を動かすかは種類の名前が指す箱の種類が決める。

use blitz_design::{MValueObject, M不変Data};

use crate::{箱の区間, 種類のデータ, 種類の名前};

/// 箱とは、トラックの上で始まりと終わりを持つ区間と、種類の名前と、種類のデータの組のことである。何を動かすかを知らない。
/// 種類の名前が無い箱は、登録簿で種類を探せないので何も呼ばれない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 箱 {
    区間: 箱の区間,
    種類: Option<種類の名前>,
    データ: 種類のデータ,
}

impl M不変Data for 箱 {}
impl MValueObject for 箱 {}

impl 箱 {
    /// 区間と種類の名前と種類のデータから、箱を作る。
    pub fn from区間と種類とデータ(区間: 箱の区間, 種類: Option<種類の名前>, データ: 種類のデータ) -> Self {
        Self { 区間, 種類, データ }
    }

    /// 箱が占める区間。
    pub fn 区間(&self) -> &箱の区間 {
        &self.区間
    }

    /// 箱の種類を名指す名前。無ければ、箱の種類を探せない。
    pub fn 種類(&self) -> Option<&種類の名前> {
        self.種類.as_ref()
    }

    /// 箱の種類だけが読むデータ。
    pub fn データ(&self) -> &種類のデータ {
        &self.データ
    }
}
