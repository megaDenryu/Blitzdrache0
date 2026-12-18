//! @explain 操作に必要な選択要素: 手動編集の層の操作のボタンを押すために、1つ以上選択していなければならない要素の条件。
//! 「押し出し」は面、「面取り」は辺のように領域が決まる操作と、「グループにする」のようにどの領域でもよい操作がある。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::要素の領域;

/// @explain 操作に必要な選択要素とは、手動編集の層の操作のボタンを押すために1つ以上選択していなければならない要素の、特定の領域の要素か、どの領域の要素でもよいかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 操作に必要な選択要素 {
    /// @explain 指した領域の要素を、1つ以上選択している。
    この領域(要素の領域),
    /// @explain 頂点・辺・面のどれでもよく、何かを1つ以上選択している。
    どの領域でもよい,
}

impl M不変Data for 操作に必要な選択要素 {}
impl MValueObject for 操作に必要な選択要素 {}
