//! @contract 地面に当たらないことは正常な入力であり、省略とは区別する。

use blitz_chunk_editing_core::{チャンク中心から測った水平の位置, 編集中のチャンク};
use blitz_design::{MParameter, MValueObject, M不変Data};

/// @proof 視野の中心が指す地面とは、シーンビューの中心を通る視線の光線が地面に当たった点か、地面に当たらないことかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 視野の中心が指す地面 {
    指している(チャンク中心から測った水平の位置),
    地面に当たらない,
}

impl M不変Data for 視野の中心が指す地面 {}
impl MValueObject for 視野の中心が指す地面 {}

impl 視野の中心が指す地面 {
    /// @contract @purpose 指している地面の点。地面に当たらなければ無い。配置を決めるコマンドが受ける形へ写す境界である。
    pub fn 地面の点(self) -> Option<チャンク中心から測った水平の位置> {
        match self {
            Self::指している(点) => Some(点),
            Self::地面に当たらない => None,
        }
    }
}

/// @proof コマンドにするためのParameterとは、パネルが求める操作を世界のファイルのコマンドにするために層6が揃える、編集中のチャンクと、視野の中心が指す地面の組のことである。
#[derive(Debug, Clone)]
pub struct コマンドにするためのParameter {
    編集中: 編集中のチャンク,
    視野の中心: 視野の中心が指す地面,
}

impl M不変Data for コマンドにするためのParameter {}
impl MParameter for コマンドにするためのParameter {}

impl コマンドにするためのParameter {
    pub fn new(編集中: 編集中のチャンク, 視野の中心: 視野の中心が指す地面) -> Self {
        Self {
            編集中, 視野の中心
        }
    }

    pub fn 編集中(&self) -> 編集中のチャンク {
        self.編集中
    }

    pub fn 視野の中心(&self) -> 視野の中心が指す地面 {
        self.視野の中心
    }

}
