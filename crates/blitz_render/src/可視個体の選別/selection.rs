//! @explain @purpose 1つの描画対象について、そのフレームの可視ID列と段別描画範囲の中でその対象が使う区間を指す。
//! IDも範囲も所有しないのは、全群のぶんを1本ずつの列へ連ねて毎フレームのヒープ確保をなくすためである。

use crate::描画束id::描画束ID;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 可視個体選択 {
    束id: 描画束ID,
    描画対象添字: usize,
    id列開始: usize,
    id列の長さ: usize,
    詳細段範囲開始: usize,
    詳細段数: usize,
}

impl 可視個体選択 {
    pub fn new(束id: 描画束ID, 描画対象添字: usize, id列開始: usize, id列の長さ: usize, 詳細段範囲開始: usize, 詳細段数: usize) -> Self {
        Self {
            束id,
            描画対象添字,
            id列開始,
            id列の長さ,
            詳細段範囲開始,
            詳細段数,
        }
    }

    pub(super) fn 束id(self) -> 描画束ID {
        self.束id
    }

    pub(super) fn 描画対象添字(self) -> usize {
        self.描画対象添字
    }

    pub(super) fn id列開始(self) -> usize {
        self.id列開始
    }

    pub(super) fn id列終端(self) -> Option<usize> {
        self.id列開始.checked_add(self.id列の長さ)
    }

    pub(super) fn 詳細段範囲開始(self) -> usize {
        self.詳細段範囲開始
    }

    pub(super) fn 詳細段範囲終端(self) -> Option<usize> {
        self.詳細段範囲開始.checked_add(self.詳細段数)
    }
}
