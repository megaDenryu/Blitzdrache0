//! @explain シェイプキーの比べ方: シェイプキーの層の欄の「比べる」の切り替えが持つ、シェイプキーを外した形と比べるかの区別。保存しない画面の状態であり、`シェイプキーの欄の状態` が持つ。

use blitz_design::{MValueObject, M不変Data};

/// @explain シェイプキーの比べ方とは、シェイプキーを外した形と比べるかの、欄の切り替えのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum シェイプキーの比べ方 {
    /// @explain 比べない。合成した形か、編集するシェイプキーだけを当てた形を映す。
    比べない,
    外した形と比べる,
}

impl M不変Data for シェイプキーの比べ方 {}
impl MValueObject for シェイプキーの比べ方 {}
