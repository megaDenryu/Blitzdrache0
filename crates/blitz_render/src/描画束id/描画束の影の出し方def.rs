//! @explain 描画束の影の出し方: その束をどの距離区分のシャドウパスへ出すかの指定。

use crate::cascade::距離区分番号;
use crate::可視個体の選別::可視パス;

/// @explain その束をどの距離区分のシャドウパスへ出すかの指定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 描画束の影の出し方 {
    全距離区分,
    最遠距離区分だけ,
    描かない,
}

impl 描画束の影の出し方 {
    pub(crate) fn パスを描くか(self, パス: 可視パス) -> bool {
        match (self, パス) {
            (_, 可視パス::シーン) | (Self::全距離区分, 可視パス::影の距離区分(_)) => true,
            (Self::最遠距離区分だけ, 可視パス::影の距離区分(距離区分番号::距離区分3)) => true,
            (Self::最遠距離区分だけ, 可視パス::影の距離区分(_)) => false,
            (Self::描かない, 可視パス::影の距離区分(_)) => false,
        }
    }
}
