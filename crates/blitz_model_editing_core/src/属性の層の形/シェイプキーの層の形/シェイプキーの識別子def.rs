//! シェイプキーの層が発行する番号。
use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// シェイプキーの識別子とは、同じ層の中で1つのシェイプキーを指し続ける番号のことである。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct シェイプキーの識別子(u32);
impl M不変Data for シェイプキーの識別子 {}
impl MValueObject for シェイプキーの識別子 {}
impl MEntityIdentifier for シェイプキーの識別子 {}
impl シェイプキーの識別子 {
    /// 保存した番号から識別子を作る。
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }
    /// 保存する番号。
    pub const fn 番号(self) -> u32 {
        self.0
    }
}
