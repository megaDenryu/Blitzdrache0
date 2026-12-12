//! 形の鍵: 入れ子を焼くときに、形を元のプレハブごとに区別する値。形の識別子はファイルが発行する番号なので、別のプレハブの形が同じ番号を持ちうる(設計書の決め5・衝突カード C3)。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::形の識別子;
use blitz_prefab_editing_core::アセットの識別子;

/// 形の鍵とは、形を持つプレハブのアセットの識別子と、そのプレハブの中の形の識別子の組のことである。大小はアセットの識別子の順、続けて形の識別子の順であり、インスタンスで描く形と重みの表の並びをこの順で決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 形の鍵 {
    アセット: アセットの識別子,
    形: 形の識別子,
}

impl M不変Data for 形の鍵 {}
impl MValueObject for 形の鍵 {}

impl 形の鍵 {
    pub(crate) const fn new(アセット: アセットの識別子, 形: 形の識別子) -> Self {
        Self { アセット, 形 }
    }

    /// 形を持つプレハブのアセットの識別子。
    pub const fn アセット(&self) -> アセットの識別子 {
        self.アセット
    }

    /// プレハブの中の形の識別子。
    pub const fn 形(&self) -> 形の識別子 {
        self.形
    }
}
