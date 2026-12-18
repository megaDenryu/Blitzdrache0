//! @explain 骨格のファイルの生成Error: 読み込んだ値で骨格のファイルの不変条件を満たせない理由。

use blitz_design::{MValueObject, M不変Data};

use super::骨格の読み方の生成Error;
use crate::{アニメーションクリップの識別子, 骨の識別子};

/// @proof 骨格のファイルの生成Errorとは、読み込んだモデルの骨格・消した骨の重みの移し先Map・アニメーションクリップの組が、骨格のファイルの不変条件(骨格の読み方の不変条件と、チャンネルが指す骨がモデルの骨格に今あること)を破っている理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 骨格のファイルの生成Error {
    #[error(transparent)]
    骨格の読み方(#[from] 骨格の読み方の生成Error),
    #[error("アニメーションクリップ{}のチャンネルが、骨格に無い骨{}を指す", .アニメーションクリップ.番号(), .骨.番号())]
    チャンネルが指す骨がモデルの骨格に無い {
        アニメーションクリップ: アニメーションクリップの識別子,
        骨: 骨の識別子,
    },
}

impl M不変Data for 骨格のファイルの生成Error {}
impl MValueObject for 骨格のファイルの生成Error {}
