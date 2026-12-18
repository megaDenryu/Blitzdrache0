//! @purpose @contract 材質の鍵: 描く面の材質を、実行用のプレハブの材質の表の項目ごとに区別する値。材質の識別子はファイルが発行する番号なので、形の鍵と同じく元のプレハブのアセットの識別子と組にする(設計書の決め5)。
//! 鍵を組むのは `from形とスロットの材質` の1か所だけである。材質の表の項目を集めるときと、描く物が材質の表の添字を探すときが同じ鍵を組むので、集めた表に鍵が無いことは起きない。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{材質の識別子, 面の材質};
use blitz_model_runtime_mesh::to材質の並び順の鍵;
use blitz_prefab_editing_core::アセットの識別子;

use crate::形の鍵;

// @proof @contract 材質の鍵とは、割り当てていない面の材質を表す1つの値か、割り当てた材質を、その材質を持つプレハブのアセットの識別子と材質の識別子の組で表す値のことである。
// 大小は未割り当てが先、続けてアセットの識別子の順、材質の識別子の順であり、材質の表の並び順をこの順で決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum 材質の鍵 {
    未割り当て,
    割り当てた材質 { アセット: アセットの識別子, 材質: 材質の識別子 },
}

impl M不変Data for 材質の鍵 {}
impl MValueObject for 材質の鍵 {}

impl 材質の鍵 {
    // @explain 形のスロットに割り振った面の材質の鍵。割り当てた材質は、形を持つプレハブの材質として区別する。
    pub(crate) fn from形とスロットの材質(形: 形の鍵, 材質: 面の材質) -> Self {
        match to材質の並び順の鍵(材質) {
            None => Self::未割り当て,
            Some(識別子) => Self::割り当てた材質 {
                アセット: 形.アセット(), 材質: 識別子
            },
        }
    }
}
