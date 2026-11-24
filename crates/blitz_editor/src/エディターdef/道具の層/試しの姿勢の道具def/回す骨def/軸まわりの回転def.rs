//! 軸まわりの回転: 回す操作の、回す軸と回した角度を対で持つ値。
//! 層4の操作量の選択肢 `ギズモの操作量::回転(軸, 角度)` から1か所で作り、輪のドラッグ・仮の姿勢・回す骨の間を、軸と角度を別々の引数や無名の組へ分けずに運ぶ。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;
use blitz_math::ラジアン;

/// 軸まわりの回転とは、回す操作の、回す座標軸と、その軸のまわりに回した角度の対のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in super::super) struct 軸まわりの回転 {
    軸: 座標軸,
    角度: ラジアン,
}

impl M不変Data for 軸まわりの回転 {}
impl MValueObject for 軸まわりの回転 {}

impl 軸まわりの回転 {
    /// 軸と、その軸のまわりに回した角度から作る。
    pub(in super::super) fn from軸と角度(軸: 座標軸, 角度: ラジアン) -> Self {
        Self { 軸, 角度 }
    }

    /// 回す座標軸。
    pub(in super::super) fn 軸(&self) -> 座標軸 {
        self.軸
    }

    /// 軸のまわりに回した角度。
    pub(in super::super) fn 角度(&self) -> ラジアン {
        self.角度
    }
}
