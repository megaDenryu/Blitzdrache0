//! 骨の操作を作れない理由: モデルの骨格の欄の骨の操作のボタンを押したが、骨の操作のコマンドを作れないときに、お知らせ欄へ出す理由。
//! 理由は2つあり、選んだ骨を消す・親を変えるのときに骨を選んでいないことと、骨を足す配置をコアが断ったこと(コアの生成の口が断った理由をそのまま持つ)である。ボタンは、骨を選んでいないとき押せない見た目にするので、前者は、欄を描いた後に選びが外れたときだけ起きる。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::骨の配置の生成Error;

/// 骨の操作を作れない理由とは、骨の操作のボタンを押したときに、骨を選んでいないことか、足す骨の配置をコアが断ったことのどちらかの理由のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum 骨の操作を作れない理由 {
    /// 消す・親を変える骨が無い(骨を1本も選んでいない)。
    骨を選んでいない,
    /// 足す骨の配置を作れない。
    足す骨の配置を作れない(骨の配置の生成Error),
}

impl M不変Data for 骨の操作を作れない理由 {}
impl MValueObject for 骨の操作を作れない理由 {}

impl fmt::Display for 骨の操作を作れない理由 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::骨を選んでいない => write!(f, "骨を選んでいない"),
            Self::足す骨の配置を作れない(誤り) => write!(f, "{誤り}"),
        }
    }
}

impl From<骨の配置の生成Error> for 骨の操作を作れない理由 {
    fn from(誤り: 骨の配置の生成Error) -> Self {
        Self::足す骨の配置を作れない(誤り)
    }
}
