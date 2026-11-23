//! 控えた形と入力の同一性で決まる変位の写し方。
use crate::位相つきのメッシュ;
use crate::位置による写し直し::変位の対応List;
use crate::属性の層の形::控えた形;
use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, PartialEq)]
pub(super) enum 変位の写し直し {
    同じ形,
    写し直す(変位の対応List),
}

impl M不変Data for 変位の写し直し {}
impl MValueObject for 変位の写し直し {}

impl 変位の写し直し {
    pub(super) fn from形と入力(形: &控えた形, 入力: &位相つきのメッシュ) -> Self {
        if 形.メッシュと同じ形か(入力) {
            Self::同じ形
        } else {
            Self::写し直す(変位の対応List::from形と入力(形, 入力))
        }
    }
}
