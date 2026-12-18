//! @explain 面の材質: 面1つに割り当てた材質か、割り当てていないこと。

use blitz_design::{MValueObject, M不変Data};

use super::材質の識別子;

/// @explain @contract @coupled @see 面の材質とは、面1つの材質の値であり、まだ割り当てていない(未割り当て)か、割り当てた材質の識別子かのどちらかのことである。
/// 未割り当ては値で表し、コアは既定の材質を持たない。未割り当ての面を灰色で描くのは画面の1か所である(境目の契約の設計の判断7)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 面の材質 {
    未割り当て,
    割り当てあり(材質の識別子),
}

impl M不変Data for 面の材質 {}
impl MValueObject for 面の材質 {}
