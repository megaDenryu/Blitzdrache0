//! @explain 世界の木の区画(種類10と11)を世界の木として読めない理由。区画の内容の長さと形の失敗は世界のファイルのreadErrorの共通の選択肢が受け持ち、ここは区画の組み合わせと世界の木の不変条件の破れを持つ。

use blitz_design::{MValueObject, M不変Data};

use super::区画kind::区画Kind;
use crate::世界の木の生成Error;

/// @proof 世界の木の区画のreadErrorとは、世界の木の区画(種類10と11)の組み合わせか内容が、世界の木として使えない理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum 世界の木の区画のreadError {
    /// @explain 世界の木の区画(種類10)があるのに、次に発行する識別子の区画(種類11)が無い。
    #[error("種類{}の区画があるのに、種類{}の区画が無い", 区画Kind::世界の木.番号(), 区画Kind::世界の木の次に発行する識別子.番号())]
    次に発行する識別子の区画が無い,
    /// @explain 区画の内容から世界の木を作れない(種類10か種類11の内容が世界の木の不変条件を破る)。
    #[error("世界の木の区画(種類{}と種類{})の内容が使えない: {理由}", 区画Kind::世界の木.番号(), 区画Kind::世界の木の次に発行する識別子.番号())]
    世界の木を作れない {
        #[source]
        理由: 世界の木の生成Error,
    },
}

impl M不変Data for 世界の木の区画のreadError {}
impl MValueObject for 世界の木の区画のreadError {}
