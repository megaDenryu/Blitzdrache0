//! @proof プレハブの型: プレハブを置いたときの、置かれる物のゲームの物の型。型を持つか、持たないか、決められないかの3つである。

use blitz_design::{MValueObject, M不変Data};
use blitz_game_catalog::ゲームの物の型の不変の識別子;

use super::プレハブの型を決められない理由;

/// @proof プレハブの型とは、プレハブを置いた先の値を適用したときの、置かれる物のゲームの物の型が、ある(型の識別子)か、無いか、参照先をたどれずに決められないかの別のことである。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum プレハブの型 {
    /// @proof 根の子のうち、型を持つものがちょうど1つあり、その型である。
    型を持つ(ゲームの物の型の不変の識別子),
    /// @proof 根の子のうち、型を持つものが無いか、2つ以上ある。
    型を持たない,
    /// @proof 根の子のインスタンスの参照先をたどれず、決められない。
    決められない(プレハブの型を決められない理由),
}

impl M不変Data for プレハブの型 {}
impl MValueObject for プレハブの型 {}

impl プレハブの型 {
    /// @explain 型を持てば、その型の識別子。型を持たないか、決められなければ None を返す。
    pub fn find型(&self) -> Option<&ゲームの物の型の不変の識別子> {
        match self {
            Self::型を持つ(型) => Some(型),
            Self::型を持たない | Self::決められない(_) => None,
        }
    }
}
