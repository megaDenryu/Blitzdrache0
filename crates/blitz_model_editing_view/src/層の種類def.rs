//! @explain @purpose 層の種類: 元の形の層と、操作の層の7種類(`操作の層の種類`)をあわせた、層の種類。
//! 層の行の種類と、選んだ層の欄の見出しと説明が、元の形の層も含めて同じ答え方で読めるようにするための型である。種類の名前と説明は、元の形の層の分をここが持ち、操作の層の分は操作の層の種類が持つ。

use blitz_design::{MValueObject, M不変Data};

use crate::操作の層の種類def::操作の層の種類;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 層の種類 {
    /// @explain 積み重ねの一番下にある、基本形(箱・円柱・球・平面)の大きさと分割数で形を作る層。
    元の形,
    /// @explain 元の形の層の上に積む、操作の層。
    操作の層(操作の層の種類),
}

impl M不変Data for 層の種類 {}
impl MValueObject for 層の種類 {}

impl 層の種類 {
    /// @explain 種類の名前。元の形の層は「元の形」、操作の層は操作の層の種類の名前である。
    pub(crate) fn 名前(self) -> &'static str {
        match self {
            Self::元の形 => "元の形",
            Self::操作の層(種類) => 種類.名前(),
        }
    }

    pub(crate) fn 説明(self) -> &'static str {
        match self {
            Self::元の形 => "基本形の大きさと分割数で、最初の形を作る",
            Self::操作の層(種類) => 種類.説明(),
        }
    }

    /// @explain 選んだ層の欄で、説明の次に出す使い方の案内。元の形の層は持たず、操作の層は操作の層の種類が持つ。
    pub(crate) fn 欄の案内(self) -> Option<&'static str> {
        match self {
            Self::元の形 => None,
            Self::操作の層(種類) => 種類.欄の案内(),
        }
    }
}
