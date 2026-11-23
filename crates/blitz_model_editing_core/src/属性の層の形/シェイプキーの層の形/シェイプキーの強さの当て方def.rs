//! シェイプキーの変位に保存した強さを当てるか、零として計算するか。
use blitz_design::{MValueObject, M不変Data};

use super::シェイプキーの強さ;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum シェイプキーの強さの当て方 {
    保存した強さ,
    零,
}

impl M不変Data for シェイプキーの強さの当て方 {}
impl MValueObject for シェイプキーの強さの当て方 {}

impl シェイプキーの強さの当て方 {
    pub(super) fn find掛ける強さ(self, 強さ: シェイプキーの強さ) -> Option<シェイプキーの強さ> {
        match self {
            Self::保存した強さ => (!強さ.零か()).then_some(強さ),
            Self::零 => None,
        }
    }
}
