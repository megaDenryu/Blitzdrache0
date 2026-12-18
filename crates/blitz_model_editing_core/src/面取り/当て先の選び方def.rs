//! @proof 当て先の選び方: 単独の面取りの層が、どの辺を対象にするかの選び方。

use blitz_design::{MValueObject, M不変Data};

use crate::グループの名前;

/// @proof @explain 当て先の選び方とは、単独の操作の層が、入力のメッシュのどの要素を対象にするかを選ぶ方法のことである。全部か、下の層から渡ってきた名前の付いたグループかのどちらかである。
/// グループを選んだときは、辺の領域からその名前のグループを参照する。グループが無いか空のとき、その層は当て先の全部を失い、入力をそのまま上へ渡す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 当て先の選び方 {
    全部,
    グループ(グループの名前),
}

impl M不変Data for 当て先の選び方 {}
impl MValueObject for 当て先の選び方 {}
