//! モデルのファイルの生成Error: 層の積み重ねと骨格が、モデルのファイルの不変条件を破っている理由。

use blitz_design::{MValueObject, M不変Data};

use crate::{層の識別子, 骨の識別子};

/// モデルのファイルの生成Errorとは、渡した層の積み重ねと骨格から、モデルのファイルを作れない理由のことである。不変条件は、スキンの層が骨格に無い骨を指さないことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum モデルのファイルの生成Error {
    /// スキンの層が、骨格に無い骨を指している。
    #[error("層{}のスキンの層が、骨格に無い骨{}を指している", .層.番号(), .骨.番号())]
    スキンの層が骨格に無い骨を指している {
        /// スキンの層の識別子。
        層: 層の識別子,
        /// 骨格に無い骨の識別子。
        骨: 骨の識別子,
    },
}

impl M不変Data for モデルのファイルの生成Error {}
impl MValueObject for モデルのファイルの生成Error {}
