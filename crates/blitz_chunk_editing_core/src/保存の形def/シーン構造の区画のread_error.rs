//! @explain シーン構造の区画(種類10と11)をシーン構造として読めない理由。区画の内容の長さと形の失敗はシーンのファイルのreadErrorの共通の選択肢が受け持ち、ここは区画の組み合わせとシーン構造の不変条件の破れを持つ。

use blitz_design::{MValueObject, M不変Data};

use super::区画kind::区画Kind;
use crate::シーン構造の生成Error;

/// @proof シーン構造の区画のreadErrorとは、シーン構造の区画(種類10と11)の組み合わせか内容が、シーン構造として使えない理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum シーン構造の区画のreadError {
    /// @explain シーン構造の区画(種類10)があるのに、次に発行する識別子の区画(種類11)が無い。
    #[error("種類{}の区画があるのに、種類{}の区画が無い", 区画Kind::シーン構造.番号(), 区画Kind::シーン構造の次に発行する識別子.番号())]
    次に発行する識別子の区画が無い,
    /// @explain 区画の内容からシーン構造を作れない(種類10か種類11の内容がシーン構造の不変条件を破る)。
    #[error("シーン構造の区画(種類{}と種類{})の内容が使えない: {理由}", 区画Kind::シーン構造.番号(), 区画Kind::シーン構造の次に発行する識別子.番号())]
    シーン構造を作れない {
        #[source]
        理由: シーン構造の生成Error,
    },
}

impl M不変Data for シーン構造の区画のreadError {}
impl MValueObject for シーン構造の区画のreadError {}
