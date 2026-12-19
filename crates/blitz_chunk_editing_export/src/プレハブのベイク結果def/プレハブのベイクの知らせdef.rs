use std::fmt;

use blitz_design::M不変Data;
use blitz_engine::アセットの識別子の表記;

use crate::ベイクの知らせ;

/// @proof プレハブのベイクの知らせとは、ベイクしたプレハブの表記と、そのプレハブのベイクの知らせの組のことである。
#[derive(Debug, Clone)]
pub struct プレハブのベイクの知らせ {
    表記: アセットの識別子の表記,
    中身: ベイクの知らせ,
}

impl M不変Data for プレハブのベイクの知らせ {}

impl プレハブのベイクの知らせ {
    pub(crate) fn from表記と中身(表記: アセットの識別子の表記, 中身: ベイクの知らせ) -> Self {
        Self { 表記, 中身 }
    }
}

impl fmt::Display for プレハブのベイクの知らせ {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "プレハブ {}: {}", self.表記.as_str(), self.中身)
    }
}
