//! @coupled @explain コンポーネントの欄の値Kind: 欄の値の種類。再生中の見せる欄の値と同じ選択肢(長さ・角度・番号・選択肢・文)を持ち、型は共有しない(判断11)。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum コンポーネントの欄の値Kind {
    /// @explain 長さ。単位はメートル。
    長さ,
    /// @explain 角度。単位はラジアン。
    角度,
    /// @explain 0から始まる番号。
    番号,
    選択肢,
    文,
}

impl M不変Data for コンポーネントの欄の値Kind {}
impl MValueObject for コンポーネントの欄の値Kind {}
