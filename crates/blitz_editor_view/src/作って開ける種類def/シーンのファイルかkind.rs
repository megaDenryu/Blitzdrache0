//! @explain シーンのファイルかKind: 作って開ける種類が、シーンのファイルの種類か、ほかの種類かの区別。
use blitz_design::{MValueObject, M不変Data};

/// @explain @contract シーンのファイルかKindとは、作って開ける種類を、シーンのファイルの種類とそれ以外に分けた区別のことである。種類を見分ける鍵を知る層6が、種類の画面での扱いの表に照らして決めて持たせる。層4は具体の種類を知らないので、この区別を決めない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum シーンのファイルかKind {
    /// @explain @contract シーンのファイルの種類である。同時に1つだけ開ける種類であり、決め打ちの答えの専用の欄を持つ。
    シーンのファイル,
    シーンのファイル以外,
}

impl M不変Data for シーンのファイルかKind {}
impl MValueObject for シーンのファイルかKind {}
