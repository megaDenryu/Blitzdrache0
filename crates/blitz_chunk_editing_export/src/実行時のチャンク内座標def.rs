//! @proof @purpose @explain 実行時のチャンク内座標: チャンクの北西角を原点とする水平の位置を、コンパイラのソースが読む単精度の長さで持つ値。
//! 編集のモデルの位置は倍精度の長さで持つため、書き出しの境界でこの型へ狭め、失敗を型付きのエラーにする。

use blitz_chunk_editing_core::チャンクの北西の角から測った水平の位置;
use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use crate::実行時のチャンク内座標の生成Error;

/// @proof 実行時のチャンク内座標とは、チャンクの北西角から東と南へ測った、単精度の長さの組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 実行時のチャンク内座標 {
    東へ測った長さ: メートル,
    南へ測った長さ: メートル,
}

impl M不変Data for 実行時のチャンク内座標 {}
impl MValueObject for 実行時のチャンク内座標 {}

impl 実行時のチャンク内座標 {
    /// @explain @contract 倍精度の位置を単精度へ狭める。有限でない位置と、単精度の範囲を超える位置は失敗にする。
    pub(crate) fn try_from北西の角から測った位置(位置: チャンクの北西の角から測った水平の位置) -> Result<Self, 実行時のチャンク内座標の生成Error> {
        let 東へ測った長さ = 位置.東へ測った長さ().try_toメートル().map_err(|_| 実行時のチャンク内座標の生成Error)?;
        let 南へ測った長さ = 位置.南へ測った長さ().try_toメートル().map_err(|_| 実行時のチャンク内座標の生成Error)?;
        Ok(Self { 東へ測った長さ, 南へ測った長さ })
    }

    pub(crate) fn 東へ測った長さ(&self) -> メートル {
        self.東へ測った長さ
    }

    pub(crate) fn 南へ測った長さ(&self) -> メートル {
        self.南へ測った長さ
    }
}
