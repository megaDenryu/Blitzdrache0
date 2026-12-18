//! @explain @contract @see 置く位置の予告: 層6 が描く前に層5 の置く位置の予告の表示へ渡す、運んでいるプレハブ(描画用に読んだ版)と、その根を置く根の空間からワールドへの変換の組。層5 はアセットの識別子からファイルを引かない。
//! 参照: `_doc/設計/ドロップの置き方をUnityに合わせる実装の設計.md` の判断4と5節。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::描画アセットの版;
use blitz_math::{ローカル, ワールド, 変換};

/// @explain 置く位置の予告とは、エクスプローラーから運んでいるプレハブの描画アセットの版と、ドロップしたときに置く点へその根を置く、根の空間からワールドへの変換の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 置く位置の予告 {
    プレハブ: 描画アセットの版,
    ワールド変換: 変換<ローカル, ワールド>,
}

impl M不変Data for 置く位置の予告 {}
impl MValueObject for 置く位置の予告 {}

impl 置く位置の予告 {
    pub fn new(プレハブ: 描画アセットの版, ワールド変換: 変換<ローカル, ワールド>) -> Self {
        Self { プレハブ, ワールド変換 }
    }

    pub fn プレハブ(&self) -> 描画アセットの版 {
        self.プレハブ
    }

    /// @explain 運んでいるプレハブの根の空間から、置く点へ置いたワールドへの変換。
    pub fn ワールド変換(&self) -> 変換<ローカル, ワールド> {
        self.ワールド変換
    }
}
