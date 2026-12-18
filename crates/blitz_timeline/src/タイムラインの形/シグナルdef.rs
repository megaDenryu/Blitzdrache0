//! @explain トラックの上のシグナル。1つの時刻だけを持つ点であり、何を起こすかは種類の名前が指すシグナルの種類が決める。

use blitz_design::{MValueObject, M不変Data};

use crate::{タイムラインの時刻, 種類のデータ, 種類の名前};

/// @explain @contract シグナルとは、トラックの上で1つの時刻だけを持つ点と、種類の名前と、種類のデータの組のことである。何を起こすかを知らない。
/// 種類の名前が無いシグナルは、登録簿で種類を探せないので何も起こらない。シグナルはクリップと重なってよく、シグナルどうしは同じ時刻にあってよい。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct シグナル {
    時刻: タイムラインの時刻,
    種類: Option<種類の名前>,
    データ: 種類のデータ,
}

impl M不変Data for シグナル {}
impl MValueObject for シグナル {}

impl シグナル {
    pub fn from時刻と種類とデータ(時刻: タイムラインの時刻, 種類: Option<種類の名前>, データ: 種類のデータ) -> Self {
        Self { 時刻, 種類, データ }
    }

    pub fn 時刻(&self) -> タイムラインの時刻 {
        self.時刻
    }

    /// @explain シグナルの種類を名指す名前。無ければ、シグナルの種類を探せない。
    pub fn 種類(&self) -> Option<&種類の名前> {
        self.種類.as_ref()
    }

    /// @explain シグナルの種類だけが読むデータ。
    pub fn データ(&self) -> &種類のデータ {
        &self.データ
    }
}
