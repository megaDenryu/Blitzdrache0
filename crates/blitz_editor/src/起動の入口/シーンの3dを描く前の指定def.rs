//! @explain シーンの3Dを描く前に、開発用の起動が本体へ返す指定を定義する。本体は、人が編集するときの指定もこの型で作る。

use blitz_design::{MValueObject, M不変Data};

use super::この描画の描き方def::この描画の描き方;
use super::カメラの向け方kind::カメラの向け方Kind;
use super::シーンビューの3dの描き直し方def::シーンビューの3Dの描き直し方;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct シーンの3Dを描く前の指定 {
    描き方: この描画の描き方,
    描き直し方: シーンビューの3Dの描き直し方,
    カメラの向け方: カメラの向け方Kind,
}

impl M不変Data for シーンの3Dを描く前の指定 {}
impl MValueObject for シーンの3Dを描く前の指定 {}

impl シーンの3Dを描く前の指定 {
    #[must_use]
    pub fn from描き方と描き直し方とカメラの向け方(描き方: この描画の描き方, 描き直し方: シーンビューの3Dの描き直し方, カメラの向け方: カメラの向け方Kind) -> Self {
        Self {
            描き方, 描き直し方, カメラの向け方
        }
    }

    #[must_use]
    pub(crate) fn 人が編集する起動の指定() -> Self {
        Self::from描き方と描き直し方とカメラの向け方(この描画の描き方::描くだけ, シーンビューの3Dの描き直し方::判定に従う, カメラの向け方Kind::そのまま)
    }

    pub fn 描き方(&self) -> この描画の描き方 {
        self.描き方
    }

    pub fn 描き直し方(&self) -> シーンビューの3Dの描き直し方 {
        self.描き直し方
    }

    pub fn カメラの向け方(&self) -> カメラの向け方Kind {
        self.カメラの向け方
    }
}
