//! コンポーネントの欄の値Kind: 欄の値の種類。再生中の見せる欄の値と同じ選択肢(長さ・角度・番号・選択肢・文)を持ち、型は共有しない(判断11)。

use blitz_design::{MValueObject, M不変Data};

/// コンポーネントの欄の値Kindとは、コンポーネントの欄の値がどの種類の値かを数え上げた列挙のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum コンポーネントの欄の値Kind {
    /// 長さ。単位はメートル。
    長さ,
    /// 角度。単位はラジアン。
    角度,
    /// 0から始まる番号。
    番号,
    /// 選べる名前の1つ。
    選択肢,
    /// 文。
    文,
}

impl M不変Data for コンポーネントの欄の値Kind {}
impl MValueObject for コンポーネントの欄の値Kind {}
