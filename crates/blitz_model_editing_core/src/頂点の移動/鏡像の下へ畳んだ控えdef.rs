//! @explain 鏡像の下へ畳んだ控え: 頂点の移動の控えを鏡像の層の下へ畳んだ結果と、畳むときに捨てた像の側の頂点。

use blitz_design::M不変Data;

use super::頂点の移動の控え;
use crate::頂点の識別子;

/// @explain @contract 鏡像の下へ畳んだ控えとは、頂点の移動の控えを、並べ替えで鏡像の層の下へ畳んだ結果の控えと、畳むときに像の側の変位を捨てた頂点(畳んだ先の識別子)の列のことである。
/// 捨てた頂点は、元の側の変位と違う像の側の変位を持っていた頂点である。手動編集の層は、箱の中の全部の控えの捨てた頂点を、同じ頂点は1つに数えて像の側の失われる値の数にする。
#[derive(Debug, Clone)]
pub(crate) struct 鏡像の下へ畳んだ控え {
    控え: 頂点の移動の控え,
    捨てた頂点list: Vec<頂点の識別子>,
}

impl M不変Data for 鏡像の下へ畳んだ控え {}

impl 鏡像の下へ畳んだ控え {
    pub(super) fn from控えと捨てた頂点list(控え: 頂点の移動の控え, 捨てた頂点list: Vec<頂点の識別子>) -> Self {
        Self { 控え, 捨てた頂点list }
    }

    pub(crate) fn 捨てた頂点list(&self) -> &[頂点の識別子] {
        &self.捨てた頂点list
    }

    pub(crate) fn into控え(self) -> 頂点の移動の控え {
        self.控え
    }
}
